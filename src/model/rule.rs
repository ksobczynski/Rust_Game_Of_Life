use crate::model::{cell::Cell, neighbourhood::Neighbourhood};
pub trait Rule<C: Cell> {
    /// Neighbours are being passed as following: N E S W (NE SE SW NW if Moore)
    fn get_next_state(&self, cell: &C, neighbourhood: &[C]) -> C;
    fn get_neighbourhood(&self) -> Neighbourhood;
}
