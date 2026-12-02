use std::path::Path;

use crate::error::Error;
use rand::random_bool;
use rand::random_range;

use crate::model::{
    cell::Cell,
    grid::{EdgeMode, Grid},
};

pub fn text_to_grid<C: Cell>(text: &str, mode: EdgeMode) -> Result<Grid<C>, Error> {
    let lines: Vec<&str> = text.lines().collect();
    let h = lines.len();
    let w = lines.first().map_or(0, |l| l.chars().count());
    if w == 0 {
        return Err(Error::EmptyText);
    }
    let mut v = Vec::with_capacity(h * w);
    // let mut line_ctr = 0;
    // let mut col_ctr = 0;
    for (y, line) in lines.iter().enumerate() {
        parse_line(line, y, w, &mut v)?;
        // line_ctr += 1;
        // col_ctr = 0;
    }
    Ok(Grid::create_from_vec(w, h, v, mode))
}
fn parse_line<C: Cell>(line: &str, y: usize, w: usize, out: &mut Vec<C>) -> Result<(), Error> {
    let line_w = line.chars().count();
    if line_w != w {
        return Err(Error::DifferentWidths {
            w1: w,
            w2: line_w,
            line: y + 1,
        });
    }
    for (x, c) in line.chars().enumerate() {
        let cell = C::from_char(c).ok_or(Error::UnknownChar {
            c,
            col: x + 1,
            row: y + 1,
        })?;
        out.push(cell);
    }
    Ok(())
}
fn generate_random<C: Cell>(width: usize, height: usize, p: f64, mode: EdgeMode) -> Grid<C> {
    let mut v: Vec<C> = Vec::with_capacity(width * height);
    let opts = C::posibble_cells();
    let opts_max = opts.len();
    for _ in 0..width * height {
        if random_bool(p) {
            v.push(opts[random_range(0..opts_max)].clone());
        } else {
            v.push(C::default());
        }
    }
    Grid::create_from_vec(width, height, v, mode)
}
pub fn build_grid<C: Cell>(
    pattern: Option<&Path>,
    width: usize,
    height: usize,
    mode: EdgeMode,
    p: f64,
) -> Result<Grid<C>, Error> {
    if width == 0 || height == 0 {
        return Err(Error::InvalidSize {
            w: width,
            h: height,
        });
    }
    match pattern {
        Some(path) => load_centered(path, width, height, mode),
        None => Ok(generate_random(width, height, p, mode)),
    }
}
fn load_centered<C: Cell>(
    path: &Path,
    width: usize,
    height: usize,
    mode: EdgeMode,
) -> Result<Grid<C>, Error> {
    let text = std::fs::read_to_string(path)?;
    let pat = text_to_grid(&text, mode)?;
    let free_x = width.checked_sub(pat.width).ok_or(Error::NotEnoughSpace)?;
    let free_y = height
        .checked_sub(pat.height)
        .ok_or(Error::NotEnoughSpace)?;
    let mut grid = Grid::create_board(width, height, mode);
    grid.paste(&pat, free_x / 2, free_y / 2)?;
    Ok(grid)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::game_of_life::LifeCell;

    #[test]
    fn cells_land_in_right_positions() {
        let grid = text_to_grid::<LifeCell>(".#\n..", EdgeMode::Dead).unwrap();
        assert_eq!(grid.read_cell(0, 0).unwrap(), &LifeCell::Dead);
        assert_eq!(grid.read_cell(1, 0).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.read_cell(0, 1).unwrap(), &LifeCell::Dead);
        assert_eq!(grid.read_cell(1, 1).unwrap(), &LifeCell::Dead);
    }

    #[test]
    fn empty_string_is_error() {
        let r = text_to_grid::<LifeCell>("", EdgeMode::Dead);
        assert!(matches!(r, Err(Error::EmptyText)));
    }

    #[test]
    fn shorter_second_row() {
        let r = text_to_grid::<LifeCell>("##\n#\n", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::DifferentWidths {
                w1: 2,
                w2: 1,
                line: 2
            })
        ));
    }

    #[test]
    fn unknown_char_position() {
        let r = text_to_grid::<LifeCell>("..\n.x\n", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::UnknownChar {
                c: 'x',
                col: 2,
                row: 2
            })
        ));
    }
}
#[cfg(test)]
mod build_grid_tests {
    use super::*;
    use crate::games::game_of_life::LifeCell;
    use std::path::PathBuf;

    const D: EdgeMode = EdgeMode::Dead;

    fn pattern(rel: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("patterns")
            .join(rel)
    }

    fn render<C: Cell>(g: &Grid<C>) -> String {
        format!("{g}")
    }

    #[test]
    fn zero_width_is_invalid_size() {
        let r = build_grid::<LifeCell>(None, 0, 5, D, 0.3);
        assert!(matches!(r, Err(Error::InvalidSize { w: 0, h: 5 })));
    }

    #[test]
    fn missing_file_is_io_error() {
        let r = build_grid::<LifeCell>(Some(Path::new("nie_istnieje.txt")), 10, 10, D, 0.3);
        assert!(matches!(r, Err(Error::Io(_))));
    }

    #[test]
    fn pattern_too_wide() {
        let r = build_grid::<LifeCell>(Some(&pattern("life/life_gosper_gun.txt")), 35, 9, D, 0.0);
        assert!(matches!(r, Err(Error::NotEnoughSpace)));
    }

    #[test]
    fn glider_centered_even_difference() {
        let g =
            build_grid::<LifeCell>(Some(&pattern("life/life_glider.txt")), 7, 7, D, 0.0).unwrap();
        let expected = "\
.......
.......
...#...
....#..
..###..
.......
.......
";
        assert_eq!(render(&g), expected);
    }

    // ---------- wszystkie pliki z patterns/ ----------

    // ----------  generate_random ----------

    #[test]
    fn build_without_pattern_is_random_with_size() {
        let g = build_grid::<LifeCell>(None, 4, 4, D, 0.0).unwrap();
        assert_eq!(render(&g), "....\n....\n....\n....\n");
    }
}
