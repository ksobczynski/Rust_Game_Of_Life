pub type Offset = (isize, isize);
/// Convention is the beigning of the terminal is (0,0) (left top);
const VON_NEUMANN: [Offset; 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

const MOORE: [Offset; 8] = [
    (0, -1),
    (1, 0),
    (0, 1),
    (-1, 0),
    (1, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
];
#[derive(Clone, Copy)]
pub enum Neighbourhood {
    Moore,
    VonNeumann,
}

impl Neighbourhood {
    pub fn get_neighbours(&self) -> &'static [Offset] {
        match self {
            Neighbourhood::Moore => &MOORE,
            Neighbourhood::VonNeumann => &VON_NEUMANN,
        }
    }
}
