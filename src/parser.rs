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
