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

#[cfg(test)]
mod tests {
    use super::*;

    const N: Offset = (0, -1);
    const E: Offset = (1, 0);
    const S: Offset = (0, 1);
    const W: Offset = (-1, 0);
    const NE: Offset = (1, -1);
    const SE: Offset = (1, 1);
    const SW: Offset = (-1, 1);
    const NW: Offset = (-1, -1);

    #[test]
    fn von_neumann_order_is_n_e_s_w() {
        assert_eq!(Neighbourhood::VonNeumann.get_neighbours(), &[N, E, S, W]);
    }

    #[test]
    fn moore_order_is_n_e_s_w_then_ne_se_sw_nw() {
        assert_eq!(
            Neighbourhood::Moore.get_neighbours(),
            &[N, E, S, W, NE, SE, SW, NW]
        );
    }

    #[test]
    fn moore_starts_with_von_neumann() {
        let moore = Neighbourhood::Moore.get_neighbours();
        let vn = Neighbourhood::VonNeumann.get_neighbours();
        assert_eq!(&moore[..4], vn);
    }

    #[test]
    fn no_self_and_no_duplicates() {
        for nb in [Neighbourhood::Moore, Neighbourhood::VonNeumann] {
            let offs = nb.get_neighbours();
            assert!(!offs.contains(&(0, 0)));
            for (i, a) in offs.iter().enumerate() {
                assert!(!offs[i + 1..].contains(a), "duplikat {a:?}");
            }
        }
    }

    #[test]
    fn moore_is_full_3x3_ring() {
        let offs = Neighbourhood::Moore.get_neighbours();
        assert_eq!(offs.len(), 8);
        assert!(offs.iter().all(|&(dx, dy)| dx.abs() <= 1 && dy.abs() <= 1));
    }

    #[test]
    fn von_neumann_is_orthogonal_only() {
        let offs = Neighbourhood::VonNeumann.get_neighbours();
        assert_eq!(offs.len(), 4);
        assert!(offs.iter().all(|&(dx, dy)| dx.abs() + dy.abs() == 1));
    }
}
