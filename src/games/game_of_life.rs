use crossterm::style::{
    Color::{DarkGrey, Red},
    Stylize,
};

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
    fn posibble_cells() -> &'static [Self] {
        &[LifeCell::Alive, LifeCell::Dead]
    }
    fn get_colored_char(&self) -> crossterm::style::StyledContent<char> {
        match self {
            LifeCell::Alive => self.get_char().with(Red),
            LifeCell::Dead => self.get_char().with(DarkGrey),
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::text_to_grid;

    fn neighbours(n: usize) -> Vec<LifeCell> {
        let mut v = vec![LifeCell::Alive; n];
        v.resize(8, LifeCell::Dead);
        v
    }

    fn run(text: &str, mode: EdgeMode, steps: usize) -> String {
        let grid = text_to_grid(text, mode).unwrap();
        let mut sim = Simulation::new(grid, LifeRule);
        for _ in 0..steps {
            sim.step();
        }
        format!("{}", sim.grid())
    }

    #[test]
    fn uses_moore() {
        assert!(matches!(LifeRule.get_neighbourhood(), Neighbourhood::Moore));
    }

    #[test]
    fn dead_cell_born_only_with_3() {
        for n in 0..=8 {
            let next = LifeRule.get_next_state(&LifeCell::Dead, &neighbours(n));
            let expected = if n == 3 {
                LifeCell::Alive
            } else {
                LifeCell::Dead
            };
            assert_eq!(next, expected, "martwa, {n} żywych sąsiadów");
        }
    }

    #[test]
    fn alive_cell_survives_only_with_2_or_3() {
        for n in 0..=8 {
            let next = LifeRule.get_next_state(&LifeCell::Alive, &neighbours(n));
            let expected = if n == 2 || n == 3 {
                LifeCell::Alive
            } else {
                LifeCell::Dead
            };
            assert_eq!(next, expected, "żywa, {n} żywych sąsiadów");
        }
    }

    #[test]
    fn block_is_still_life() {
        let block = "....\n.##.\n.##.\n....\n";
        assert_eq!(run(block, EdgeMode::Dead, 1), block);
        assert_eq!(run(block, EdgeMode::Dead, 5), block);
    }

    #[test]
    fn glider_moves_diagonally_every_4_steps() {
        let start = ".#....\n..#...\n###...\n......\n......\n......";
        let after = "......\n..#...\n...#..\n.###..\n......\n......\n";
        assert_eq!(run(start, EdgeMode::Dead, 4), after);
    }

    #[test]
    fn glider_wraps_around_torus() {
        let start = ".#....\n..#...\n###...\n......\n......\n......";
        assert_eq!(run(start, EdgeMode::Wrap, 24), format!("{start}\n"));
    }

    #[test]
    fn game_creates_empty_board() {
        let sim = game(3, 2, EdgeMode::Dead);
        assert_eq!(sim.epochs(), 0);
        assert_eq!(format!("{}", sim.grid()), "...\n...\n");
    }
}
