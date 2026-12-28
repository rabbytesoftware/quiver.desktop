use std::collections::VecDeque;

use super::RefusedPress;

#[derive(Debug, Default, PartialEq)]
pub struct WaitingRefusals {
    told: Option<RefusedPress>,
    waiting: VecDeque<RefusedPress>,
}

impl WaitingRefusals {
    pub fn add(
        &mut self,
        press: RefusedPress,
    ) {
        let last = self.waiting.back().or(self.told.as_ref());
        if last != Some(&press) {
            self.waiting.push_back(press);
        }
    }

    pub fn begin_the_next(&mut self) -> Option<RefusedPress> {
        if self.told.is_some() {
            return None;
        }
        self.told = self.waiting.pop_front();
        self.told.clone()
    }

    pub fn was_told(&mut self) {
        self.told = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(title: &str) -> RefusedPress {
        RefusedPress::saying(title.into(), "No room left.".into())
    }

    #[test]
    fn refusals_are_told_in_turn_and_none_twice_in_a_row() {
        let mut refusals = WaitingRefusals::default();
        for title in ["a", "a", "b", "a"] {
            refusals.add(press(title));
        }
        let mut told = Vec::new();
        while let Some(next) = refusals.begin_the_next() {
            assert_eq!(refusals.begin_the_next(), None, "one at a time");
            told.push(next.title);
            refusals.was_told();
        }
        assert_eq!(told, ["a", "b", "a"]);
    }

    #[test]
    fn what_is_told_now_does_not_wait_again_and_is_told_anew_after_it() {
        let mut refusals = WaitingRefusals::default();
        refusals.add(press("a"));
        assert_eq!(refusals.begin_the_next(), Some(press("a")));
        refusals.add(press("a"));
        refusals.was_told();
        assert_eq!(refusals.begin_the_next(), None);
        refusals.add(press("a"));
        assert_eq!(refusals.begin_the_next(), Some(press("a")));
    }
}
