use crate::error::Error;
use crate::model::{cell::Cell, neighbourhood::Offset, rule::Rule};
use std::fmt;

#[derive(Clone, PartialEq, Eq, Copy, Debug)]
pub enum EdgeMode {
    Dead,
    Wrap,
}
pub struct Grid<C: Cell> {
    pub width: usize,
    pub height: usize,
    cells: Vec<C>,
    buf_cells: Vec<C>,
    mode: EdgeMode,
}

impl<C: Cell> Grid<C> {
    // fn itoxy(&self, i: usize) -> (usize, usize) {
    //     (i % self.width, i / self.width)
    // }
    pub fn paste(&mut self, pattern: &Grid<C>, x: usize, y: usize) -> Result<(), Error> {
        let fits_x = x
            .checked_add(pattern.width)
            .is_some_and(|end| end <= self.width);
        let fits_y = y
            .checked_add(pattern.height)
            .is_some_and(|end| end <= self.height);
        if !(fits_x && fits_y) {
            return Err(Error::NotEnoughSpace);
        }
        for (r, row) in pattern.cells.chunks_exact(pattern.width).enumerate() {
            let dst = (y + r) * self.width + x;
            self.cells[dst..dst + pattern.width].clone_from_slice(row);
        }
        Ok(())
    }
    fn xytoi(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
    fn index(&self, x: usize, y: usize) -> Result<usize, Error> {
        if x < self.width && y < self.height {
            return Ok(self.xytoi(x, y));
        }
        Err(Error::OutOfBounds { x, y })
    }
    fn get_cell(&self, x: isize, y: isize) -> C {
        match self.mode {
            EdgeMode::Dead => {
                if x < self.width as isize && y < self.height as isize && x >= 0 && y >= 0 {
                    self.cells[self.xytoi(x as usize, y as usize)].clone()
                } else {
                    C::default()
                }
            }
            EdgeMode::Wrap => {
                let x1 = x.rem_euclid(self.width as isize);
                let y1 = y.rem_euclid(self.height as isize);
                self.cells[self.xytoi(x1 as usize, y1 as usize)].clone()
            }
        }
    }
    fn neighbours(&self, x: usize, y: usize, off: &[Offset], nb: &mut Vec<C>) {
        nb.clear();
        for o in off {
            nb.push(self.get_cell(x as isize + o.0, y as isize + o.1));
        }
    }
    pub fn create_board(w: usize, h: usize, mode: EdgeMode) -> Grid<C> {
        Grid {
            width: w,
            height: h,
            cells: vec![C::default(); w * h],
            buf_cells: Vec::with_capacity(w * h),
            mode,
        }
    }
    pub fn create_from_vec(w: usize, h: usize, v: Vec<C>, mode: EdgeMode) -> Grid<C> {
        Grid {
            width: w,
            height: h,
            cells: v,
            buf_cells: Vec::with_capacity(w * h),
            mode,
        }
    }
    pub fn read_cell(&self, x: usize, y: usize) -> Result<&C, Error> {
        let i = self.index(x, y)?;
        Ok(&self.cells[i])
    }
    pub fn insert_cell(&mut self, x: usize, y: usize, val: C) -> Result<(), Error> {
        let i = self.index(x, y)?;
        self.cells[i] = val;
        Ok(())
    }
    pub fn sim_gen<R: Rule<C>>(&mut self, rule: &R) {
        self.buf_cells.clear();
        let mut nb_slice = Vec::new(); //optimization buffer, no unnecesarry temporary allocs
        let nb = rule.get_neighbourhood().get_neighbours();
        for y in 0..self.height {
            for x in 0..self.width {
                let i = self.xytoi(x, y);
                self.neighbours(x, y, nb, &mut nb_slice);
                self.buf_cells
                    .push(rule.get_next_state(&self.cells[i], &nb_slice));
            }
        }
        std::mem::swap(&mut self.cells, &mut self.buf_cells);
    }
    pub fn colored(&self) -> ColoredGrid<'_, C> {
        ColoredGrid { grid: self }
    }
}

impl<C: Cell> fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.cells.chunks_exact(self.width) {
            for cell in row {
                write!(f, "{}", cell.get_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub struct ColoredGrid<'a, C: Cell> {
    grid: &'a Grid<C>,
}

impl<'a, C: Cell> fmt::Display for ColoredGrid<'a, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.grid.cells.chunks_exact(self.grid.width) {
            for cell in row {
                write!(f, "{}", cell.get_colored_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::game_of_life::{LifeCell, LifeRule};
    use crate::model::neighbourhood::Neighbourhood;
    use crate::parser::text_to_grid;

    fn life(text: &str, mode: EdgeMode) -> Grid<LifeCell> {
        text_to_grid(text, mode).unwrap()
    }

    struct ShiftRight;
    impl Rule<LifeCell> for ShiftRight {
        fn get_neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }
        fn get_next_state(&self, _cell: &LifeCell, nb: &[LifeCell]) -> LifeCell {
            nb[3].clone()
        }
    }

    // ---------- tworzenie, odczyt, zapis ----------

    #[test]
    fn new_board_is_default() {
        let g = Grid::<LifeCell>::create_board(3, 2, EdgeMode::Dead);
        assert_eq!(format!("{g}"), "...\n...\n");
    }

    #[test]
    fn insert_then_read() {
        let mut g = Grid::<LifeCell>::create_board(3, 2, EdgeMode::Dead);
        g.insert_cell(2, 1, LifeCell::Alive).unwrap();
        assert_eq!(g.read_cell(2, 1).unwrap(), &LifeCell::Alive);
        assert_eq!(format!("{g}"), "...\n..#\n");
    }

    #[test]
    fn insert_overwrites() {
        let mut g = life("#", EdgeMode::Dead);
        g.insert_cell(0, 0, LifeCell::Dead).unwrap();
        assert_eq!(g.read_cell(0, 0).unwrap(), &LifeCell::Dead);
    }

    #[test]
    fn read_out_of_bounds() {
        let g = Grid::<LifeCell>::create_board(3, 2, EdgeMode::Dead);
        assert!(matches!(
            g.read_cell(3, 0),
            Err(Error::OutOfBounds { x: 3, y: 0 })
        ));
        assert!(matches!(
            g.read_cell(0, 2),
            Err(Error::OutOfBounds { x: 0, y: 2 })
        ));
        assert!(matches!(
            g.read_cell(usize::MAX, usize::MAX),
            Err(Error::OutOfBounds { .. })
        ));
    }

    #[test]
    fn read_out_of_bounds_also_in_wrap() {
        let g = Grid::<LifeCell>::create_board(3, 2, EdgeMode::Wrap);
        assert!(matches!(
            g.read_cell(3, 0),
            Err(Error::OutOfBounds { x: 3, y: 0 })
        ));
    }

    #[test]
    fn insert_out_of_bounds_leaves_grid_unchanged() {
        let mut g = Grid::<LifeCell>::create_board(2, 2, EdgeMode::Dead);
        let r = g.insert_cell(2, 0, LifeCell::Alive);
        assert!(matches!(r, Err(Error::OutOfBounds { x: 2, y: 0 })));
        assert_eq!(format!("{g}"), "..\n..\n");
    }

    // ---------- EdgeMode: komórki poza siatką (2a) ----------

    #[test]
    fn dead_outside_is_default() {
        let g = life("##\n##", EdgeMode::Dead);
        assert_eq!(g.get_cell(-1, 0), LifeCell::Dead);
        assert_eq!(g.get_cell(0, -1), LifeCell::Dead);
        assert_eq!(g.get_cell(2, 0), LifeCell::Dead);
        assert_eq!(g.get_cell(0, 2), LifeCell::Dead);
        assert_eq!(g.get_cell(1, 1), LifeCell::Alive);
    }

    #[test]
    fn wrap_outside_is_other_side() {
        let g = life("#..\n...\n..#", EdgeMode::Wrap);
        assert_eq!(g.get_cell(-1, -1), LifeCell::Alive); // -> (2, 2)
        assert_eq!(g.get_cell(3, 3), LifeCell::Alive); // -> (0, 0)
        assert_eq!(g.get_cell(-1, 0), LifeCell::Dead); // -> (2, 0)
        assert_eq!(g.get_cell(-4, -4), LifeCell::Alive);
    }

    // ---------- sim_gen ----------

    #[test]
    fn sim_gen_uses_only_previous_generation() {
        let mut g = life("#....", EdgeMode::Dead);
        g.sim_gen(&ShiftRight);
        assert_eq!(format!("{g}"), ".#...\n");
    }

    #[test]
    fn shift_dead_falls_off_edge() {
        let mut g = life("...#", EdgeMode::Dead);
        g.sim_gen(&ShiftRight);
        assert_eq!(format!("{g}"), "....\n");
    }

    #[test]
    fn shift_wrap_comes_back() {
        let mut g = life("...#", EdgeMode::Wrap);
        g.sim_gen(&ShiftRight);
        assert_eq!(format!("{g}"), "#...\n");
    }

    #[test]
    fn several_generations_in_a_row() {
        let mut g = life("#...", EdgeMode::Wrap);
        for _ in 0..4 {
            g.sim_gen(&ShiftRight);
        }
        assert_eq!(format!("{g}"), "#...\n");
    }

    #[test]
    fn life_dead_vs_wrap_differ() {
        let start = "###\n...\n...";

        let mut dead = life(start, EdgeMode::Dead);
        dead.sim_gen(&LifeRule);
        assert_eq!(format!("{dead}"), ".#.\n.#.\n...\n");

        let mut wrap = life(start, EdgeMode::Wrap);
        wrap.sim_gen(&LifeRule);
        assert_eq!(format!("{wrap}"), "###\n###\n###\n");
    }

    // ---------- paste i NotEnoughSpace  ----------

    #[test]
    fn paste_in_middle() {
        let mut g = Grid::<LifeCell>::create_board(4, 4, EdgeMode::Dead);
        g.paste(&life("##\n#.", EdgeMode::Dead), 1, 1).unwrap();
        assert_eq!(format!("{g}"), "....\n.##.\n.#..\n....\n");
    }

    #[test]
    fn paste_exactly_to_bottom_right_corner() {
        let mut g = Grid::<LifeCell>::create_board(3, 3, EdgeMode::Dead);
        g.paste(&life("##\n##", EdgeMode::Dead), 1, 1).unwrap();
        assert_eq!(format!("{g}"), "...\n.##\n.##\n");
    }

    #[test]
    fn paste_same_size() {
        let mut g = Grid::<LifeCell>::create_board(2, 2, EdgeMode::Dead);
        g.paste(&life("#.\n.#", EdgeMode::Dead), 0, 0).unwrap();
        assert_eq!(format!("{g}"), "#.\n.#\n");
    }

    #[test]
    fn paste_overwrites_whole_region() {
        let mut g = life("###\n###", EdgeMode::Dead);
        g.paste(&life(".", EdgeMode::Dead), 1, 0).unwrap();
        assert_eq!(format!("{g}"), "#.#\n###\n");
    }

    #[test]
    fn paste_one_too_far_x() {
        let mut g = Grid::<LifeCell>::create_board(3, 3, EdgeMode::Dead);
        let r = g.paste(&life("##", EdgeMode::Dead), 2, 0);
        assert!(matches!(r, Err(Error::NotEnoughSpace)));
    }

    #[test]
    fn paste_one_too_far_y() {
        let mut g = Grid::<LifeCell>::create_board(3, 3, EdgeMode::Dead);
        let r = g.paste(&life("#\n#", EdgeMode::Dead), 0, 2);
        assert!(matches!(r, Err(Error::NotEnoughSpace)));
    }

    #[test]
    fn paste_pattern_bigger_than_grid() {
        let mut g = Grid::<LifeCell>::create_board(2, 2, EdgeMode::Dead);
        let r = g.paste(&life("###", EdgeMode::Dead), 0, 0);
        assert!(matches!(r, Err(Error::NotEnoughSpace)));
    }

    #[test]
    fn paste_huge_offset_no_overflow() {
        let mut g = Grid::<LifeCell>::create_board(2, 2, EdgeMode::Dead);
        let r = g.paste(&life("#", EdgeMode::Dead), usize::MAX, 0);
        assert!(matches!(r, Err(Error::NotEnoughSpace)));
    }

    #[test]
    fn failed_paste_leaves_grid_unchanged() {
        let mut g = Grid::<LifeCell>::create_board(2, 2, EdgeMode::Dead);
        let _ = g.paste(&life("##\n##", EdgeMode::Dead), 1, 1);
        assert_eq!(format!("{g}"), "..\n..\n");
    }

    // ---------- Display (2d) ----------

    #[test]
    fn display_one_line_per_row() {
        let g = life("#.\n.#\n##", EdgeMode::Dead);
        let s = format!("{g}");
        assert_eq!(s.lines().count(), 3);
        assert!(s.lines().all(|l| l.chars().count() == 2));
    }
    // ---------- siatki prostokątne: ----------

    #[test]
    fn wrap_rectangular_uses_width_for_x_and_height_for_y() {
        let g = life("#..\n...", EdgeMode::Wrap);
        assert_eq!(g.get_cell(3, 0), LifeCell::Alive);
        assert_eq!(g.get_cell(0, 2), LifeCell::Alive);
        assert_eq!(g.get_cell(-3, -2), LifeCell::Alive);
        assert_eq!(g.get_cell(2, 0), LifeCell::Dead);
        assert_eq!(g.get_cell(0, 1), LifeCell::Dead);
    }

    #[test]
    fn dead_rectangular_bounds() {
        let g = life("..#", EdgeMode::Dead);
        assert_eq!(g.get_cell(2, 0), LifeCell::Alive);
        assert_eq!(g.get_cell(0, 1), LifeCell::Dead);
        assert_eq!(g.get_cell(3, 0), LifeCell::Dead);
    }

    // ---------- komórka jest własnym sąsiadem ----------

    #[test]
    fn wrap_1x1_every_neighbour_is_the_cell_itself() {
        let g = life("#", EdgeMode::Wrap);
        for &(dx, dy) in Neighbourhood::Moore.get_neighbours() {
            assert_eq!(g.get_cell(dx, dy), LifeCell::Alive, "({dx}, {dy})");
        }
    }

    #[test]
    fn life_1x1_wrap_alive_dies_of_overcrowding() {
        let mut g = life("#", EdgeMode::Wrap);
        g.sim_gen(&LifeRule);
        assert_eq!(format!("{g}"), ".\n");
    }

    #[test]
    fn life_1x1_dead_mode_alive_dies_of_loneliness() {
        let mut g = life("#", EdgeMode::Dead);
        g.sim_gen(&LifeRule);
        assert_eq!(format!("{g}"), ".\n");
    }

    #[test]
    fn life_2x2_wrap_neighbours_counted_with_repetition() {
        let mut one = life("#.\n..", EdgeMode::Wrap);
        one.sim_gen(&LifeRule);
        assert_eq!(format!("{one}"), "..\n..\n");

        let mut full = life("##\n##", EdgeMode::Wrap);
        full.sim_gen(&LifeRule);
        assert_eq!(format!("{full}"), "..\n..\n");
    }

    #[test]
    fn langton_ant_on_1x1_torus_comes_back() {
        use crate::games::langtons_ant::{LangtonCell, LangtonRule};
        let mut g: Grid<LangtonCell> = text_to_grid("^", EdgeMode::Wrap).unwrap();
        g.sim_gen(&LangtonRule);
        assert_eq!(format!("{g}"), "R\n");
        g.sim_gen(&LangtonRule);
        assert_eq!(format!("{g}"), "^\n");
    }

    // ---------- paste ----------

    #[test]
    fn paste_does_not_wrap_in_wrap_mode() {
        let mut g = Grid::<LifeCell>::create_board(3, 3, EdgeMode::Wrap);
        let r = g.paste(&life("##", EdgeMode::Dead), 2, 0);
        assert!(matches!(r, Err(Error::NotEnoughSpace)));
        assert_eq!(format!("{g}"), "...\n...\n...\n");
    }

    // ---------- wymiar 0 ----------

    #[test]
    #[should_panic(expected = "chunk size must be non-zero")]
    fn zero_width_display_panics() {
        let g = Grid::<LifeCell>::create_board(0, 3, EdgeMode::Dead);
        let _ = format!("{g}");
    }

    #[test]
    fn zero_height_is_empty_but_does_not_panic() {
        let mut g = Grid::<LifeCell>::create_board(3, 0, EdgeMode::Wrap);
        g.sim_gen(&LifeRule);
        assert_eq!(format!("{g}"), "");
        assert!(matches!(g.read_cell(0, 0), Err(Error::OutOfBounds { .. })));
    }
}
