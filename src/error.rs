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
    // #[error("Unexpected Error")]
    // UnexpectedError,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as StdError;
    use std::io;

    fn all_variants() -> Vec<Error> {
        vec![
            Error::OutOfBounds { x: 3, y: 7 },
            Error::DifferentWidths {
                w1: 11,
                w2: 22,
                line: 33,
            },
            Error::UnknownChar {
                col: 12,
                row: 34,
                c: 'ż',
            },
            Error::EmptyText,
            Error::NotEnoughSpace,
            Error::Io(io::Error::new(io::ErrorKind::NotFound, "brak pliku")),
            Error::InvalidSize { w: 4, h: 0 },
        ]
    }

    #[test]
    fn out_of_bounds_shows_coordinates() {
        let msg = Error::OutOfBounds { x: 3, y: 7 }.to_string();
        assert!(msg.contains("(3, 7)"), "{msg}");
    }

    #[test]
    fn different_widths_shows_both_widths_and_line() {
        let msg = Error::DifferentWidths {
            w1: 11,
            w2: 22,
            line: 33,
        }
        .to_string();
        for part in ["11", "22", "33"] {
            assert!(msg.contains(part), "brak {part} w: {msg}");
        }
    }

    #[test]
    fn unknown_char_shows_char_and_position() {
        let msg = Error::UnknownChar {
            col: 12,
            row: 34,
            c: 'ż',
        }
        .to_string();
        for part in ["ż", "12", "34"] {
            assert!(msg.contains(part), "brak {part} w: {msg}");
        }
    }

    #[test]
    fn invalid_size_shows_dimensions() {
        let msg = Error::InvalidSize { w: 4, h: 0 }.to_string();
        assert!(msg.contains("4x0"), "{msg}");
    }

    #[test]
    fn every_message_is_one_nonempty_line() {
        for e in all_variants() {
            let msg = e.to_string();
            assert!(!msg.is_empty(), "{e:?}");
            assert!(!msg.contains('\n'), "{e:?}: {msg}");
        }
    }

    // ---------- Io ----------

    #[test]
    fn io_error_converts_with_from() {
        let e: Error = io::Error::new(io::ErrorKind::NotFound, "brak pliku").into();
        assert!(matches!(&e, Error::Io(inner) if inner.kind() == io::ErrorKind::NotFound));
        assert!(e.to_string().contains("brak pliku"), "{e}");
    }

    #[test]
    fn question_mark_converts_io_error() {
        fn read() -> Result<String, Error> {
            Ok(std::fs::read_to_string("/nie/istnieje/plik.txt")?)
        }
        assert!(
            matches!(read(), Err(Error::Io(ref inner)) if inner.kind() == io::ErrorKind::NotFound)
        );
    }

    #[test]
    fn io_error_is_available_as_source() {
        let e = Error::Io(io::Error::new(io::ErrorKind::PermissionDenied, "nie wolno"));
        let src = e.source().expect("Io powinno miec source");
        assert_eq!(src.to_string(), "nie wolno");
    }

    #[test]
    fn other_variants_have_no_source() {
        for e in all_variants() {
            if !matches!(e, Error::Io(_)) {
                assert!(e.source().is_none(), "{e:?}");
            }
        }
    }
}
