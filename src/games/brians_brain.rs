use crate::model::{
    cell::Cell,
    grid::{EdgeMode, Grid},
    neighbourhood::Neighbourhood,
    rule::Rule,
    sim::Simulation,
};
use crossterm::style::{
    Color::{AnsiValue, DarkRed, Magenta, Red},
    Stylize,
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
    fn posibble_cells() -> &'static [Self] {
        &[BrainCell::On, BrainCell::Off, BrainCell::Dying]
    }
    fn get_colored_char(&self) -> crossterm::style::StyledContent<char> {
        match self {
            BrainCell::Dying => BrainCell::On.get_char().with(AnsiValue(52)),
            BrainCell::Off => self.get_char().stylize(),
            BrainCell::On => self.get_char().with(AnsiValue(196)),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::text_to_grid;

    fn neighbours(on: usize, dying: usize) -> Vec<BrainCell> {
        let mut v = vec![BrainCell::On; on];
        v.extend(vec![BrainCell::Dying; dying]);
        v.resize(8, BrainCell::Off);
        v
    }

    fn run(text: &str, steps: usize) -> String {
        let grid = text_to_grid(text, EdgeMode::Dead).unwrap();
        let mut sim = Simulation::new(grid, BrainRule);
        for _ in 0..steps {
            sim.step();
        }
        format!("{}", sim.grid())
    }

    #[test]
    fn uses_moore() {
        assert!(matches!(
            BrainRule.get_neighbourhood(),
            Neighbourhood::Moore
        ));
    }

    #[test]
    fn off_turns_on_only_with_exactly_2_on() {
        for n in 0..=8 {
            let next = BrainRule.get_next_state(&BrainCell::Off, &neighbours(n, 0));
            let expected = if n == 2 {
                BrainCell::On
            } else {
                BrainCell::Off
            };
            assert_eq!(next, expected, "wyłączona, {n} włączonych sąsiadów");
        }
    }

    #[test]
    fn on_always_becomes_dying() {
        for n in 0..=8 {
            let next = BrainRule.get_next_state(&BrainCell::On, &neighbours(n, 0));
            assert_eq!(next, BrainCell::Dying, "włączona, {n} włączonych sąsiadów");
        }
    }

    #[test]
    fn dying_always_becomes_off() {
        for n in 0..=8 {
            let next = BrainRule.get_next_state(&BrainCell::Dying, &neighbours(n, 0));
            assert_eq!(next, BrainCell::Off, "umierająca, {n} włączonych sąsiadów");
        }
    }

    #[test]
    fn dying_neighbours_do_not_count_as_on() {
        for dying in 0..=6 {
            let next = BrainRule.get_next_state(&BrainCell::Off, &neighbours(2, dying));
            assert_eq!(next, BrainCell::On, "2 włączone + {dying} umierających");
        }
        let next = BrainRule.get_next_state(&BrainCell::Off, &neighbours(1, 1));
        assert_eq!(next, BrainCell::Off);
        let next = BrainRule.get_next_state(&BrainCell::Off, &neighbours(0, 2));
        assert_eq!(next, BrainCell::Off);
    }

    #[test]
    fn single_cell_dies_out_in_two_steps() {
        let start = "...\n.#.\n...";
        assert_eq!(run(start, 1), "...\n.o.\n...\n");
        assert_eq!(run(start, 2), "...\n...\n...\n");
    }

    #[test]
    fn pair_of_cells_evolution() {
        let start = "....\n.##.\n....";
        assert_eq!(run(start, 1), ".##.\n.oo.\n.##.\n");
        assert_eq!(run(start, 2), ".oo.\n#..#\n.oo.\n");
    }

    #[test]
    fn game_creates_empty_board() {
        let sim = game(3, 2, EdgeMode::Dead);
        assert_eq!(sim.epochs(), 0);
        assert_eq!(format!("{}", sim.grid()), "...\n...\n");
    }
}
