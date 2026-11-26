use p1::model::{
    cell::Cell,
    grid::{EdgeMode, Grid},
    neighbourhood::Neighbourhood,
    rule::Rule,
    sim::Simulation,
};

#[derive(Clone, PartialEq, Default, Debug)]
enum DemoCell {
    #[default]
    Dead,
    Alive,
}

impl Cell for DemoCell {
    fn get_char(&self) -> char {
        match self {
            DemoCell::Dead => '.',
            DemoCell::Alive => '#',
        }
    }
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(DemoCell::Dead),
            '#' => Some(DemoCell::Alive),
            _ => None,
        }
    }
}

struct DemoLife;

impl Rule<DemoCell> for DemoLife {
    fn get_next_state(&self, cell: &DemoCell, nb: &[DemoCell]) -> DemoCell {
        let alive = nb.iter().filter(|n| **n == DemoCell::Alive).count();
        match (cell, alive) {
            (DemoCell::Alive, 2 | 3) | (DemoCell::Dead, 3) => DemoCell::Alive,
            _ => DemoCell::Dead,
        }
    }
    fn get_neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }
}

fn main() -> Result<(), String> {
    let mut grid = Grid::<DemoCell>::create_board(7, 5, EdgeMode::Dead);
    for x in 2..5 {
        grid.insert_cell(x, 2, DemoCell::Alive)?;
    }

    let mut sim = Simulation::new(grid, DemoLife);

    for _ in 0..3 {
        println!("pokolenie {}:\n{}", sim.epochs(), sim.grid());
        sim.step();
    }
    Ok(())
}
