use crate::model::{
    cell::Cell,
    grid::{EdgeMode, Grid},
    neighbourhood::Neighbourhood,
    rule::Rule,
    sim::Simulation,
};

#[derive(Clone, PartialEq, Default, Debug)]
pub enum BrainCell {
    On,
    #[default]
    Off,
    Dying,
}

impl Cell for BrainCell {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '#' => Some(BrainCell::On),
            '.' => Some(BrainCell::Off),
            'o' => Some(BrainCell::Dying),
            _ => None,
        }
    }
    fn get_char(&self) -> char {
        match self {
            BrainCell::On => '#',
            BrainCell::Off => '.',
            BrainCell::Dying => 'o',
        }
    }
}

pub struct BrainRule;
impl Rule<BrainCell> for BrainRule {
    fn get_neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }
    fn get_next_state(&self, cell: &BrainCell, neighbourhood: &[BrainCell]) -> BrainCell {
        let n_alive = neighbourhood
            .iter()
            .filter(|a| matches!(a, BrainCell::On))
            .count();
        match (cell, n_alive) {
            (BrainCell::Off, 2) => BrainCell::On,
            (BrainCell::On, _) => BrainCell::Dying,
            (BrainCell::Dying, _) => BrainCell::Off,
            (BrainCell::Off, _) => BrainCell::Off,
        }
    }
}
pub fn game(w: usize, h: usize, mode: EdgeMode) -> Simulation<BrainCell, BrainRule> {
    Simulation::new(Grid::create_board(w, h, mode), BrainRule)
}
