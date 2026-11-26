use crate::model::{
    cell::Cell,
    grid::{EdgeMode, Grid},
    neighbourhood::Neighbourhood,
    rule::Rule,
    sim::Simulation,
};

#[derive(Clone, PartialEq, Default, Debug)]
pub enum LifeCell {
    Alive,
    #[default]
    Dead,
}

impl Cell for LifeCell {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '#' => Some(LifeCell::Alive),
            '.' => Some(LifeCell::Dead),
            _ => None,
        }
    }
    fn get_char(&self) -> char {
        match self {
            LifeCell::Alive => '#',
            LifeCell::Dead => '.',
        }
    }
}

pub struct LifeRule;
impl Rule<LifeCell> for LifeRule {
    fn get_neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }
    fn get_next_state(&self, cell: &LifeCell, neighbourhood: &[LifeCell]) -> LifeCell {
        let n_alive = neighbourhood
            .iter()
            .filter(|a| matches!(a, LifeCell::Alive))
            .count();
        match (cell, n_alive) {
            (LifeCell::Alive, 2..=3) | (LifeCell::Dead, 3) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}
pub fn game(w: usize, h: usize, mode: EdgeMode) -> Simulation<LifeCell, LifeRule> {
    Simulation::new(Grid::create_board(w, h, mode), LifeRule)
}
