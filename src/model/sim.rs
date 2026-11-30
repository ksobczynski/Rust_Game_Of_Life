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
    pub fn grid_mut(&mut self) -> &mut Grid<C> {
        &mut self.grid
    }
    pub fn epochs(&self) -> usize {
        self.epochs
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::game_of_life::{LifeCell, LifeRule};
    use crate::model::grid::EdgeMode;
    use crate::parser::text_to_grid;

    const BLINKER_H: &str = ".....\n.....\n.###.\n.....\n.....";
    const BLINKER_V: &str = ".....\n..#..\n..#..\n..#..\n.....\n";

    fn life(text: &str) -> Grid<LifeCell> {
        text_to_grid(text, EdgeMode::Dead).unwrap()
    }

    #[test]
    fn new_starts_at_zero_with_given_grid() {
        let sim = Simulation::new(life(BLINKER_H), LifeRule);
        assert_eq!(sim.epochs(), 0);
        assert_eq!(format!("{}", sim.grid()), format!("{BLINKER_H}\n"));
    }

    #[test]
    fn step_increments_epochs() {
        let mut sim = Simulation::new(life(BLINKER_H), LifeRule);
        for expected in 1..=5 {
            sim.step();
            assert_eq!(sim.epochs(), expected);
        }
    }

    #[test]
    fn step_is_exactly_one_sim_gen() {
        let mut sim = Simulation::new(life(BLINKER_H), LifeRule);
        let mut manual = life(BLINKER_H);

        sim.step();
        manual.sim_gen(&LifeRule);

        assert_eq!(format!("{}", sim.grid()), format!("{manual}"));
    }

    #[test]
    fn blinker_period_two() {
        let mut sim = Simulation::new(life(BLINKER_H), LifeRule);
        sim.step();
        assert_eq!(format!("{}", sim.grid()), BLINKER_V);
        sim.step();
        assert_eq!(format!("{}", sim.grid()), format!("{BLINKER_H}\n"));
        assert_eq!(sim.epochs(), 2);
    }
}
