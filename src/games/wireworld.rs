use crossterm::style::{
    Color::{Black, Blue, Red, Yellow},
    Stylize,
};

use crate::{
    games::wireworld::WireCell::{Conductor, Head, Tail},
    model::{cell::Cell, neighbourhood::Neighbourhood::Moore, rule::Rule},
};

#[derive(Clone, PartialEq, Default, Debug)]
pub enum WireCell {
    #[default]
    Empty,
    Conductor,
    Head,
    Tail,
}
impl Cell for WireCell {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(WireCell::Empty),
            'h' => Some(WireCell::Head),
            't' => Some(WireCell::Tail),
            '#' => Some(WireCell::Conductor),
            _ => None,
        }
    }
    fn get_char(&self) -> char {
        match self {
            WireCell::Empty => '.',
            WireCell::Conductor => '#',
            WireCell::Head => 'h',
            WireCell::Tail => 't',
        }
    }
    fn posibble_cells() -> &'static [Self] {
        &[
            WireCell::Empty,
            WireCell::Conductor,
            WireCell::Tail,
            WireCell::Head,
        ]
    }
    fn get_colored_char(&self) -> crossterm::style::StyledContent<char> {
        match self {
            WireCell::Empty => self.get_char().with(Black),
            WireCell::Head => self.get_char().with(Blue),
            WireCell::Tail => self.get_char().with(Red),
            WireCell::Conductor => self.get_char().with(Yellow),
        }
    }
}

pub struct WireRule;
impl Rule<WireCell> for WireRule {
    fn get_neighbourhood(&self) -> crate::model::neighbourhood::Neighbourhood {
        Moore
    }
    fn get_next_state(&self, cell: &WireCell, neighbourhood: &[WireCell]) -> WireCell {
        match cell {
            WireCell::Conductor => {
                if [1, 2].contains(&neighbourhood.iter().filter(|c| matches!(c, Head)).count()) {
                    Head
                } else {
                    Conductor
                }
            }
            Head => Tail,
            Tail => Conductor,
            WireCell::Empty => WireCell::Empty,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        model::{grid::EdgeMode, sim::Simulation},
        parser::text_to_grid,
    };

    fn neighbours(heads: usize, tails: usize) -> Vec<WireCell> {
        let mut v = vec![WireCell::Head; heads];
        v.extend(vec![WireCell::Tail; tails]);
        v.resize(8, WireCell::Conductor);
        v
    }

    fn run(text: &str, mode: EdgeMode, steps: usize) -> String {
        let grid = text_to_grid(text, mode).unwrap();
        let mut sim = Simulation::new(grid, WireRule);
        for _ in 0..steps {
            sim.step();
        }
        format!("{}", sim.grid())
    }

    #[test]
    fn head_becomes_tail_and_tail_becomes_conductor() {
        for n in 0..=8 {
            let nb = neighbours(n, 0);
            assert_eq!(
                WireRule.get_next_state(&WireCell::Head, &nb),
                WireCell::Tail
            );
            assert_eq!(
                WireRule.get_next_state(&WireCell::Tail, &nb),
                WireCell::Conductor
            );
        }
    }

    #[test]
    fn conductor_becomes_head_only_with_1_or_2_heads() {
        for n in 0..=8 {
            let next = WireRule.get_next_state(&WireCell::Conductor, &neighbours(n, 0));
            let expected = if n == 1 || n == 2 {
                WireCell::Head
            } else {
                WireCell::Conductor
            };
            assert_eq!(next, expected, "przewodnik, {n} głów");
        }
    }

    #[test]
    fn electron_disappears_at_edge_in_dead_mode() {
        let start = ".....\n###th\n.....";
        assert_eq!(run(start, EdgeMode::Dead, 1), ".....\n####t\n.....\n");
        assert_eq!(run(start, EdgeMode::Dead, 2), ".....\n#####\n.....\n");
    }

    #[test]
    fn electron_wraps_around_in_wrap_mode() {
        let start = ".....\n###th\n.....";
        assert_eq!(run(start, EdgeMode::Wrap, 1), ".....\nh###t\n.....\n");
    }

    #[test]
    fn clock_pattern_has_period_10() {
        let text = include_str!("../../patterns/wireworld/wire_clock.txt");
        let clock = |steps| {
            run(text, EdgeMode::Dead, steps)
                .lines()
                .map(|l| l[..7].to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(clock(0), clock(10));
        assert_ne!(clock(0), clock(5));
    }
}
