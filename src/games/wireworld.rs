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
        return Moore;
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
