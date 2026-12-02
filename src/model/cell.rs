use std::fmt::Debug;

use crossterm::style::{StyledContent, Stylize};

pub trait Cell: Clone + PartialEq + Default + Debug + 'static {
    fn get_char(&self) -> char;
    fn from_char(c: char) -> Option<Self>;
    fn posibble_cells() -> &'static [Self];
    fn get_colored_char(&self) -> StyledContent<char> {
        self.get_char().stylize()
    }
    fn next_state(&self) -> Self {
        let idx = match Self::posibble_cells().iter().position(|c| c == self) {
            Some(i) => i,
            None => return Self::default(),
        };
        match Self::posibble_cells()
            .get((idx + 1) % Self::posibble_cells().len())
            .cloned()
        {
            Some(e) => e,
            None => Self::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::{
        brians_brain::BrainCell, game_of_life::LifeCell, langtons_ant::LangtonCell,
    };
    use std::any::type_name;

    fn accepted_chars<C: Cell>() -> Vec<char> {
        (0u8..128)
            .map(char::from)
            .filter(|&c| C::from_char(c).is_some())
            .collect()
    }

    fn check_roundtrip<C: Cell>() {
        for c in C::posibble_cells() {
            assert_eq!(
                C::from_char(c.get_char()).as_ref(),
                Some(c),
                "{}: {c:?}",
                type_name::<C>()
            );
        }
    }

    fn check_from_char_matches_list<C: Cell>() {
        let mut from_list: Vec<char> = C::posibble_cells().iter().map(|c| c.get_char()).collect();
        let mut accepted = accepted_chars::<C>();
        from_list.sort();
        accepted.sort();
        assert_eq!(accepted, from_list, "{}", type_name::<C>());
    }

    fn check_default_is_dot<C: Cell>() {
        assert_eq!(C::default().get_char(), '.', "{}", type_name::<C>());
    }

    // ---------- testy ----------

    #[test]
    fn roundtrip_char() {
        check_roundtrip::<LifeCell>();
        check_roundtrip::<BrainCell>();
        check_roundtrip::<LangtonCell>();
    }

    #[test]
    fn from_char_accepts_exactly_listed_chars() {
        check_from_char_matches_list::<LifeCell>();
        check_from_char_matches_list::<BrainCell>();
        check_from_char_matches_list::<LangtonCell>();
    }

    #[test]
    fn default_cell_is_dot() {
        check_default_is_dot::<LifeCell>();
        check_default_is_dot::<BrainCell>();
        check_default_is_dot::<LangtonCell>();
    }
}
