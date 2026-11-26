use crate::model::cell::Cell;
use crate::model::grid::Grid;
use crate::model::rule::Rule;

pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    epochs: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Self {
            grid,
            rule,
            epochs: 0,
        }
    }
    pub fn step(&mut self) {
        self.grid.sim_gen(&self.rule);
        self.epochs += 1;
    }

    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }
    pub fn epochs(&self) -> usize {
        self.epochs
    }
}
