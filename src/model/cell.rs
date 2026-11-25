use std::fmt::Debug;

pub trait Cell: Clone + PartialEq + Default + Debug {
    fn get_char(&self) -> char;
    fn from_char(c: char) -> Option<Self>;
}
