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
    if h == 0 {
        return Err(Error::EmptyText);
    }
    let w = lines[0].chars().count();
    if w == 0 {
        return Err(Error::EmptyText);
    }
    let mut v = Vec::with_capacity(h * w);
    // let mut line_ctr = 0;
    // let mut col_ctr = 0;
    for (y, line) in lines.iter().enumerate() {
        // if line.1.chars().count() == 0 {
        //     return Err(Error::EmptyText);
        // }
        let line_n = line.chars().count();
        if line_n != w {
            return Err(Error::DifferentWidths {
                w1: w,
                w2: line_n,
                line: y + 1,
            });
        }
        for (x, c) in line.chars().enumerate() {
            let ch = match C::from_char(c) {
                Some(x) => x,
                None => {
                    return Err(Error::UnknownChar {
                        c,
                        col: x + 1,
                        row: y + 1,
                    });
                }
            };
            v.push(ch);
            // col_ctr += 1;
        }
        // line_ctr += 1;
        // col_ctr = 0;
    }
    Ok(Grid::create_from_vec(w, h, v, mode))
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

    let mut grid = Grid::create_board(width, height, mode);
    match pattern {
        Some(path) => {
            let text = std::fs::read_to_string(path)?;
            let pat = text_to_grid(&text, mode)?;
            grid.paste(
                &pat,
                width.checked_sub(pat.width).ok_or(Error::NotEnoughSpace)? / 2,
                height
                    .checked_sub(pat.height)
                    .ok_or(Error::NotEnoughSpace)?
                    / 2,
            )?;
            Ok(grid)
        }
        None => Ok(generate_random(width, height, p, mode)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::{
        brians_brain::BrainCell,
        game_of_life::LifeCell,
        langtons_ant::{Colour, Direction, LangtonCell},
    };

    // ---------- poprawne wzorce ----------

    #[test]
    fn display_roundtrip_life() {
        let text = ".#.\n##.\n";
        let grid = text_to_grid::<LifeCell>(text, EdgeMode::Dead).unwrap();
        assert_eq!(format!("{grid}"), text);
    }

    #[test]
    fn cells_land_in_right_positions() {
        let grid = text_to_grid::<LifeCell>(".#\n..", EdgeMode::Dead).unwrap();
        assert_eq!(grid.read_cell(0, 0).unwrap(), &LifeCell::Dead);
        assert_eq!(grid.read_cell(1, 0).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.read_cell(0, 1).unwrap(), &LifeCell::Dead);
        assert_eq!(grid.read_cell(1, 1).unwrap(), &LifeCell::Dead);
    }

    #[test]
    fn size_comes_from_text() {
        let grid = text_to_grid::<LifeCell>("...\n...", EdgeMode::Dead).unwrap();
        assert!(grid.read_cell(2, 1).is_ok());
        assert!(matches!(
            grid.read_cell(3, 0),
            Err(Error::OutOfBounds { x: 3, y: 0 })
        ));
        assert!(matches!(
            grid.read_cell(0, 2),
            Err(Error::OutOfBounds { x: 0, y: 2 })
        ));
    }

    #[test]
    fn single_cell() {
        let grid = text_to_grid::<LifeCell>("#", EdgeMode::Dead).unwrap();
        assert_eq!(grid.read_cell(0, 0).unwrap(), &LifeCell::Alive);
        assert!(grid.read_cell(1, 0).is_err());
    }

    #[test]
    fn windows_line_endings() {
        let grid = text_to_grid::<LifeCell>("#.\r\n.#\r\n", EdgeMode::Dead).unwrap();
        assert_eq!(format!("{grid}"), "#.\n.#\n");
    }

    #[test]
    fn all_brain_symbols() {
        let grid = text_to_grid::<BrainCell>(".#o", EdgeMode::Dead).unwrap();
        assert_eq!(grid.read_cell(0, 0).unwrap(), &BrainCell::Off);
        assert_eq!(grid.read_cell(1, 0).unwrap(), &BrainCell::On);
        assert_eq!(grid.read_cell(2, 0).unwrap(), &BrainCell::Dying);
    }

    #[test]
    fn all_langton_symbols() {
        use Colour::{Black, White};
        use Direction::{Down, Left, Right, Up};
        let text = ".#^>v<URDL";
        let expected = [
            LangtonCell::Empty(White),
            LangtonCell::Empty(Black),
            LangtonCell::Ant(White, Up),
            LangtonCell::Ant(White, Right),
            LangtonCell::Ant(White, Down),
            LangtonCell::Ant(White, Left),
            LangtonCell::Ant(Black, Up),
            LangtonCell::Ant(Black, Right),
            LangtonCell::Ant(Black, Down),
            LangtonCell::Ant(Black, Left),
        ];
        let grid = text_to_grid::<LangtonCell>(text, EdgeMode::Dead).unwrap();
        for (x, cell) in expected.iter().enumerate() {
            assert_eq!(grid.read_cell(x, 0).unwrap(), cell, "kolumna {x}");
        }
    }

    // ---------- EmptyText ----------

    #[test]
    fn empty_string_is_error() {
        let r = text_to_grid::<LifeCell>("", EdgeMode::Dead);
        assert!(matches!(r, Err(Error::EmptyText)));
    }

    #[test]
    fn only_newline_is_error() {
        let r = text_to_grid::<LifeCell>("\n", EdgeMode::Dead);
        assert!(matches!(r, Err(Error::EmptyText)));
    }

    // ---------- DifferentWidths ----------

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
    fn longer_later_row() {
        let r = text_to_grid::<LifeCell>("#\n.\n##", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::DifferentWidths {
                w1: 1,
                w2: 2,
                line: 3
            })
        ));
    }

    #[test]
    fn trailing_empty_line_is_error() {
        let r = text_to_grid::<LifeCell>("#\n\n", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::DifferentWidths {
                w1: 1,
                w2: 0,
                line: 2
            })
        ));
    }

    // ---------- UnknownChar ----------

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

    #[test]
    fn unknown_char_first_cell() {
        let r = text_to_grid::<LifeCell>("?.", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::UnknownChar {
                c: '?',
                col: 1,
                row: 1
            })
        ));
    }

    #[test]
    fn symbol_valid_only_for_other_automaton() {
        assert!(text_to_grid::<BrainCell>("o", EdgeMode::Dead).is_ok());
        let r = text_to_grid::<LifeCell>("o", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::UnknownChar {
                c: 'o',
                col: 1,
                row: 1
            })
        ));
    }

    #[test]
    fn column_counts_chars_not_bytes() {
        let r = text_to_grid::<LifeCell>("ą.x", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::UnknownChar {
                c: 'ą',
                col: 1,
                row: 1
            })
        ));
        let r = text_to_grid::<LifeCell>("..\nąx", EdgeMode::Dead);
        assert!(matches!(
            r,
            Err(Error::UnknownChar {
                c: 'ą',
                col: 1,
                row: 2
            })
        ));
    }
}
#[cfg(test)]
mod build_grid_tests {
    use super::*;
    use crate::games::{
        brians_brain::BrainCell, game_of_life::LifeCell, langtons_ant::LangtonCell,
    };
    use std::path::PathBuf;

    const D: EdgeMode = EdgeMode::Dead;

    // ---------- helpery ----------

    fn pattern(rel: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("patterns")
            .join(rel)
    }

    struct TempFile(PathBuf);
    impl TempFile {
        fn new(name: &str, content: &str) -> Self {
            let p = std::env::temp_dir().join(format!("p1_{}_{name}.txt", std::process::id()));
            std::fs::write(&p, content).unwrap();
            TempFile(p)
        }
    }
    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn render<C: Cell>(g: &Grid<C>) -> String {
        format!("{g}")
    }

    // ---------- A. walidacja rozmiaru ----------

    #[test]
    fn zero_width_is_invalid_size() {
        let r = build_grid::<LifeCell>(None, 0, 5, D, 0.3);
        assert!(matches!(r, Err(Error::InvalidSize { w: 0, h: 5 })));
    }

    #[test]
    fn zero_height_is_invalid_size() {
        let r = build_grid::<LifeCell>(None, 5, 0, D, 0.3);
        assert!(matches!(r, Err(Error::InvalidSize { w: 5, h: 0 })));
    }

    #[test]
    fn size_checked_before_reading_file() {
        let r = build_grid::<LifeCell>(Some(Path::new("nie_istnieje.txt")), 0, 5, D, 0.3);
        assert!(matches!(r, Err(Error::InvalidSize { .. })));
    }

    // ----------  błędy pliku ----------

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
    fn pattern_too_tall() {
        let r = build_grid::<LifeCell>(Some(&pattern("life/life_gosper_gun.txt")), 36, 8, D, 0.0);
        assert!(matches!(r, Err(Error::NotEnoughSpace)));
    }

    #[test]
    fn pattern_exact_fit_equals_file() {
        let path = pattern("life/life_gosper_gun.txt");
        let g = build_grid::<LifeCell>(Some(&path), 36, 9, D, 0.0).unwrap();
        let file = std::fs::read_to_string(&path).unwrap();
        assert_eq!(render(&g).trim_end(), file.trim_end());
    }

    #[test]
    fn parse_error_from_file_is_propagated() {
        let f = TempFile::new("unknown_char", ".x.\n...");
        let r = build_grid::<LifeCell>(Some(&f.0), 10, 10, D, 0.0);
        assert!(matches!(
            r,
            Err(Error::UnknownChar {
                c: 'x',
                col: 2,
                row: 1
            })
        ));
    }

    #[test]
    fn different_widths_in_file_is_propagated() {
        let f = TempFile::new("widths", "...\n..");
        let r = build_grid::<LifeCell>(Some(&f.0), 10, 10, D, 0.0);
        assert!(matches!(
            r,
            Err(Error::DifferentWidths {
                w1: 3,
                w2: 2,
                line: 2
            })
        ));
    }

    #[test]
    fn empty_file_is_empty_text() {
        let f = TempFile::new("empty", "");
        let r = build_grid::<LifeCell>(Some(&f.0), 10, 10, D, 0.0);
        assert!(matches!(r, Err(Error::EmptyText)));
    }

    // ---------- wyśrodkowanie ----------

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

    #[test]
    fn glider_centered_odd_difference_rounds_down() {
        let g =
            build_grid::<LifeCell>(Some(&pattern("life/life_glider.txt")), 6, 6, D, 0.0).unwrap();
        let expected = "\
......
..#...
...#..
.###..
......
......
";
        assert_eq!(render(&g), expected);
    }

    #[test]
    fn rectangular_grid_centering() {
        let g =
            build_grid::<BrainCell>(Some(&pattern("brain/brain_block.txt")), 6, 3, D, 0.0).unwrap();
        assert_eq!(render(&g), "..##..\n..##..\n......\n");
    }

    #[test]
    fn pattern_keeps_edge_mode() {
        let path = pattern("life/life_blinker.txt");
        let mut dead = build_grid::<LifeCell>(Some(&path), 3, 3, EdgeMode::Dead, 0.0).unwrap();
        let mut wrap = build_grid::<LifeCell>(Some(&path), 3, 3, EdgeMode::Wrap, 0.0).unwrap();
        dead.sim_gen(&crate::games::game_of_life::LifeRule);
        wrap.sim_gen(&crate::games::game_of_life::LifeRule);
        assert_ne!(render(&dead), render(&wrap));
    }

    // ---------- wszystkie pliki z patterns/ ----------

    #[test]
    fn all_life_patterns_load() {
        for f in [
            "life/life_blinker.txt",
            "life/life_glider.txt",
            "life/life_gosper_gun.txt",
        ] {
            assert!(
                build_grid::<LifeCell>(Some(&pattern(f)), 40, 40, D, 0.0).is_ok(),
                "{f}"
            );
        }
    }

    #[test]
    fn brain_pattern_loads() {
        assert!(
            build_grid::<BrainCell>(Some(&pattern("brain/brain_block.txt")), 40, 40, D, 0.0)
                .is_ok()
        );
    }

    #[test]
    fn langton_pattern_loads() {
        assert!(
            build_grid::<LangtonCell>(Some(&pattern("langton/ant_single.txt")), 40, 40, D, 0.0)
                .is_ok()
        );
    }

    // ----------  generate_random ----------

    #[test]
    fn random_has_requested_size() {
        let g = generate_random::<LifeCell>(7, 3, 0.5, D);
        assert_eq!((g.width, g.height), (7, 3));
        let s = render(&g);
        let lines: Vec<&str> = s.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|l| l.chars().count() == 7));
    }

    #[test]
    fn random_p0_is_all_default() {
        let g = generate_random::<BrainCell>(5, 5, 0.0, D);
        for y in 0..5 {
            for x in 0..5 {
                assert_eq!(*g.read_cell(x, y).unwrap(), BrainCell::default());
            }
        }
    }

    #[test]
    fn build_without_pattern_is_random_with_size() {
        let g = build_grid::<LifeCell>(None, 4, 4, D, 0.0).unwrap();
        assert_eq!(render(&g), "....\n....\n....\n....\n");
    }
}
