use crossterm::style::{
    Color::{DarkGrey, Grey, Red, Yellow},
    Stylize,
};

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
    fn posibble_cells() -> &'static [Self] {
        &[
            LangtonCell::Empty(Colour::Black),
            LangtonCell::Empty(Colour::White),
            LangtonCell::Ant(Colour::Black, Direction::Down),
            LangtonCell::Ant(Colour::White, Direction::Down),
            LangtonCell::Ant(Colour::Black, Direction::Up),
            LangtonCell::Ant(Colour::White, Direction::Up),
            LangtonCell::Ant(Colour::Black, Direction::Left),
            LangtonCell::Ant(Colour::White, Direction::Left),
            LangtonCell::Ant(Colour::Black, Direction::Right),
            LangtonCell::Ant(Colour::White, Direction::Right),
        ]
    }
    fn get_colored_char(&self) -> crossterm::style::StyledContent<char> {
        match self {
            LangtonCell::Empty(Colour::Black) => self.get_char().with(DarkGrey),
            LangtonCell::Empty(Colour::White) => self.get_char().with(DarkGrey),
            LangtonCell::Ant(Colour::White, _) => self.get_char().with(Yellow),
            LangtonCell::Ant(Colour::Black, d) => {
                LangtonCell::Ant(Colour::White, *d).get_char().with(Red)
            }
        }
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
#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::text_to_grid;

    fn run(text: &str, mode: EdgeMode, steps: usize) -> String {
        let grid = text_to_grid(text, mode).unwrap();
        let mut sim = Simulation::new(grid, LangtonRule);
        for _ in 0..steps {
            sim.step();
        }
        format!("{}", sim.grid())
    }

    #[test]
    fn uses_von_neumann() {
        assert!(matches!(
            LangtonRule.get_neighbourhood(),
            Neighbourhood::VonNeumann
        ));
    }

    #[test]
    fn default_is_white_without_ant() {
        assert_eq!(LangtonCell::default(), LangtonCell::Empty(Colour::White));
    }

    #[test]
    fn turns_are_inverse() {
        for d in [
            Direction::Up,
            Direction::Right,
            Direction::Down,
            Direction::Left,
        ] {
            assert_eq!(d.turned_right().turned_left(), d);
            assert_eq!(
                d.turned_right()
                    .turned_right()
                    .turned_right()
                    .turned_right(),
                d
            );
        }
    }

    #[test]
    fn white_turn_right_flip_and_move() {
        assert_eq!(run("...\n.^.\n...", EdgeMode::Dead, 1), "...\n.#>\n...\n");
    }

    #[test]
    fn black_turn_left_flip_and_move() {
        assert_eq!(run("...\n.U.\n...", EdgeMode::Dead, 1), "...\n<..\n...\n");
    }

    #[test]
    fn each_direction_on_white() {
        assert_eq!(run("...\n.>.\n...", EdgeMode::Dead, 1), "...\n.#.\n.v.\n");
        assert_eq!(run("...\n.v.\n...", EdgeMode::Dead, 1), "...\n<#.\n...\n");
        assert_eq!(run("...\n.<.\n...", EdgeMode::Dead, 1), ".^.\n.#.\n...\n");
    }

    #[test]
    fn ant_arriving_on_black_keeps_cell_colour() {
        assert_eq!(run("...\n.^#\n...", EdgeMode::Dead, 1), "...\n.#R\n...\n");
    }

    #[test]
    fn first_four_steps_from_white() {
        let start = ".....\n.....\n..^..\n.....\n.....";
        let after = ".....\n.....\n..U#.\n..##.\n.....\n";
        assert_eq!(run(start, EdgeMode::Dead, 4), after);
    }

    #[test]
    fn ant_leaving_dead_grid_disappears() {
        assert_eq!(run("..^", EdgeMode::Dead, 1), "..#\n");
    }

    #[test]
    fn ant_leaving_wrap_grid_comes_back() {
        assert_eq!(run("..^", EdgeMode::Wrap, 1), ">.#\n");
    }

    #[test]
    fn collision_first_in_n_e_s_w_wins() {
        let start = ".>.\n^..\n...";
        assert_eq!(run(start, EdgeMode::Dead, 1), ".#.\n#v.\n...\n");
    }

    #[test]
    fn ant_count_is_preserved_without_edges() {
        let start = "......\n......\n..^...\n......\n......\n......";
        let out = run(start, EdgeMode::Wrap, 50);
        let ants = out.chars().filter(|c| "^>v<URDL".contains(*c)).count();
        assert_eq!(ants, 1);
    }

    #[test]
    fn game_creates_empty_board() {
        let sim = game(3, 2, EdgeMode::Dead);
        assert_eq!(sim.epochs(), 0);
        assert_eq!(format!("{}", sim.grid()), "...\n...\n");
    }
}
