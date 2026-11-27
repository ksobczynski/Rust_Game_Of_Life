use crate::error::Error;
use crate::model::{cell::Cell, neighbourhood::Offset, rule::Rule};
use std::fmt;

#[derive(Clone, PartialEq, Eq, Copy, Debug)]
pub enum EdgeMode {
    Dead,
    Wrap,
}
pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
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
