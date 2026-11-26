use crate::model::{
    cell::Cell,
    grid::{EdgeMode, Grid},
    neighbourhood::Neighbourhood,
    rule::Rule,
    sim::Simulation,
};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Colour {
    White,
    Black,
}
impl Colour {
    pub fn flipped(self) -> Colour {
        match self {
            Colour::White => Colour::Black,
            Colour::Black => Colour::White,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub fn turned_right(self) -> Direction {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }
    pub fn turned_left(self) -> Direction {
        match self {
            Direction::Up => Direction::Left,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Right,
            Direction::Right => Direction::Up,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum LangtonCell {
    Empty(Colour),
    Ant(Colour, Direction),
}
impl Default for LangtonCell {
    fn default() -> Self {
        LangtonCell::Empty(Colour::White)
    }
}

impl Cell for LangtonCell {
    fn get_char(&self) -> char {
        match self {
            LangtonCell::Empty(Colour::White) => '.',
            LangtonCell::Empty(Colour::Black) => '#',
            LangtonCell::Ant(Colour::White, d) => match d {
                Direction::Up => '^',
                Direction::Right => '>',
                Direction::Down => 'v',
                Direction::Left => '<',
            },
            LangtonCell::Ant(Colour::Black, d) => match d {
                Direction::Up => 'U',
                Direction::Right => 'R',
                Direction::Down => 'D',
                Direction::Left => 'L',
            },
        }
    }

    fn from_char(c: char) -> Option<Self> {
        use Colour::{Black, White};
        use Direction::{Down, Left, Right, Up};
        let cell = match c {
            '.' => LangtonCell::Empty(White),
            '#' => LangtonCell::Empty(Black),
            '^' => LangtonCell::Ant(White, Up),
            '>' => LangtonCell::Ant(White, Right),
            'v' => LangtonCell::Ant(White, Down),
            '<' => LangtonCell::Ant(White, Left),
            'U' => LangtonCell::Ant(Black, Up),
            'R' => LangtonCell::Ant(Black, Right),
            'D' => LangtonCell::Ant(Black, Down),
            'L' => LangtonCell::Ant(Black, Left),
            _ => return None,
        };
        Some(cell)
    }
}
// mamy kolejność N E S W stąd taka kolejność i tu
const TOWARDS_ME: [Direction; 4] = [
    Direction::Down,
    Direction::Left,
    Direction::Up,
    Direction::Right,
];

fn turned(colour: Colour, dir: Direction) -> Direction {
    match colour {
        Colour::White => dir.turned_right(),
        Colour::Black => dir.turned_left(),
    }
}
fn arriving_ant(neighbours: &[LangtonCell]) -> Option<Direction> {
    for i in 0..TOWARDS_ME.len() {
        if let LangtonCell::Ant(colour, dir) = &neighbours[i] {
            let new_dir = turned(*colour, *dir);
            if new_dir == TOWARDS_ME[i] {
                return Some(new_dir);
            }
        }
    }
    None
}
pub struct LangtonRule;
impl Rule<LangtonCell> for LangtonRule {
    fn get_neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn get_next_state(&self, cell: &LangtonCell, neighbours: &[LangtonCell]) -> LangtonCell {
        let colour = match cell {
            LangtonCell::Empty(c) => *c,
            LangtonCell::Ant(c, _) => c.flipped(),
        };
        match arriving_ant(neighbours) {
            Some(dir) => LangtonCell::Ant(colour, dir),
            None => LangtonCell::Empty(colour),
        }
    }
}
pub fn game(w: usize, h: usize, mode: EdgeMode) -> Simulation<LangtonCell, LangtonRule> {
    Simulation::new(Grid::create_board(w, h, mode), LangtonRule)
}
