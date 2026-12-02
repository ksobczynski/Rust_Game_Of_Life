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
    use crate::games::game_of_life::LifeCell;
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

    #[test]
    fn insert_then_read() {
        let mut g = Grid::<LifeCell>::create_board(3, 2, EdgeMode::Dead);
        g.insert_cell(2, 1, LifeCell::Alive).unwrap();
        assert_eq!(g.read_cell(2, 1).unwrap(), &LifeCell::Alive);
        assert_eq!(format!("{g}"), "...\n..#\n");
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

    #[test]
    fn sim_gen_uses_only_previous_generation() {
        let mut g = life("#....", EdgeMode::Dead);
        g.sim_gen(&ShiftRight);
        assert_eq!(format!("{g}"), ".#...\n");
    }
}
