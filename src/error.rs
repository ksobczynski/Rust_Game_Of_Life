#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cell ({x}, {y}) is out of bounds")]
    OutOfBounds { x: usize, y: usize },
    #[error("encountered at 2 rows with differing length: {w1}, {w2} at line {line}")]
    DifferentWidths { w1: usize, w2: usize, line: usize },
    #[error("encountered unrecognized char: {c} at col: {col},row: {row}")]
    UnknownChar { col: usize, row: usize, c: char },

    #[error("cannot create an empty grid")]
    EmptyText,

    #[error("The grid cannot be inserted, because it doesnt fit within the existing grid")]
    NotEnoughSpace,

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid grid size: {w}x{h}")]
    InvalidSize { w: usize, h: usize },
}
