use crate::error::Error;

use crate::model::{
    cell::Cell,
    grid::{EdgeMode, Grid},
};

pub fn text_to_grid<C: Cell>(text: &str, mode: EdgeMode) -> Result<Grid<C>, Error> {
    let lines: Vec<&str> = text.lines().collect();
    let h = lines.len();
    if h == 0 {
        return Err(Error::EmptyText);
    }
    let w = lines[0].chars().count();
    if w == 0 {
        return Err(Error::EmptyText);
    }
    let mut v = Vec::with_capacity(h * w);
    // let mut line_ctr = 0;
    // let mut col_ctr = 0;
    for (y, line) in lines.iter().enumerate() {
        // if line.1.chars().count() == 0 {
        //     return Err(Error::EmptyText);
        // }
        let line_n = line.chars().count();
        if line_n != w {
            return Err(Error::DifferentWidths {
                w1: w,
                w2: line_n,
                line: y + 1,
            });
        }
        for (x, c) in line.chars().enumerate() {
            let ch = match C::from_char(c) {
                Some(x) => x,
                None => {
                    return Err(Error::UnknownChar {
                        c: c,
                        col: x + 1,
                        row: y + 1,
                    });
                }
            };
            v.push(ch);
            // col_ctr += 1;
        }
        // line_ctr += 1;
        // col_ctr = 0;
    }
    Ok(Grid::create_from_vec(w, h, v, mode))
}
