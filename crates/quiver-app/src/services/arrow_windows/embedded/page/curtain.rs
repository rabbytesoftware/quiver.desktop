#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(in super::super) struct Curtain {
    drawn: bool,
    keys_wanted: bool,
}

impl Curtain {
    #[must_use]
    pub fn asks_for_keys(&mut self) -> bool {
        self.keys_wanted = true;
        self.drawn
    }

    #[must_use]
    pub fn opens(&mut self) -> bool {
        let first = !self.drawn;
        self.drawn = true;
        first && self.keys_wanted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_gets_the_keyboard_once_it_has_drawn() {
        let mut curtain = Curtain::default();
        assert!(!curtain.asks_for_keys());
        assert!(curtain.opens());
        assert!(curtain.asks_for_keys());
    }

    #[test]
    fn a_page_nobody_wants_to_type_in_draws_without_taking_the_keyboard() {
        let mut curtain = Curtain::default();
        assert!(!curtain.opens());
        assert!(curtain.asks_for_keys());
    }

    #[test]
    fn drawing_again_after_a_reload_takes_nothing() {
        let mut curtain = Curtain::default();
        assert!(!curtain.asks_for_keys());
        assert!(curtain.opens());
        assert!(!curtain.opens());
    }
}
