use std::{cmp::min, time::Duration};

use crate::{
    error::Error,
    model::{cell::Cell, rule::Rule, sim::Simulation},
};

pub struct App<C: Cell, R: Rule<C>> {
    pub sim: Simulation<C, R>,
    pub cursor: (usize, usize),
    paused: bool,
    delay_base: Duration,
    speed_factor: f64,
    pub end: bool,
}

impl<C: Cell, R: Rule<C>> App<C, R> {
    pub fn new(sim: Simulation<C, R>, delay: Duration) -> App<C, R> {
        Self {
            sim,
            delay_base: delay,
            cursor: (0, 0),
            paused: false,
            speed_factor: 1.0,
            end: false,
        }
    }
    pub fn cursor_move(&mut self, dx: isize, dy: isize) {
        self.cursor.1 = self
            .cursor
            .1
            .saturating_add_signed(dy)
            .min(self.sim.grid().height - 1);

        self.cursor.0 = self
            .cursor
            .0
            .saturating_add_signed(dx)
            .min(self.sim.grid().width - 1);
    }
    pub fn switch_cell(&mut self) -> Result<(), Error> {
        let cell = self
            .sim
            .grid()
            .read_cell(self.cursor.0, self.cursor.1)?
            .next_state();
        self.sim
            .grid_mut()
            .insert_cell(self.cursor.0, self.cursor.1, cell)
    }

    pub fn pause(&mut self) {
        self.paused = !self.paused;
    }
    pub fn step(&mut self) {
        self.sim.step();
    }
    pub fn faster(&mut self) {
        self.speed_factor = (self.speed_factor + 0.25).clamp(0.25, 4.0);
    }
    pub fn slower(&mut self) {
        self.speed_factor = (self.speed_factor - 0.25).clamp(0.25, 4.0);
    }
    pub fn delay(&self) -> Duration {
        Duration::div_f64(self.delay_base, self.speed_factor)
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn speed_factor(&self) -> f64 {
        self.speed_factor
    }
}
