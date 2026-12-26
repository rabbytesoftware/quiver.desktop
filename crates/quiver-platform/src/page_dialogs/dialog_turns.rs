use std::cell::{Cell, RefCell};
use std::time::Instant;

use super::{DialogPace, DialogTurn};

#[derive(Debug, Default)]
pub struct DialogTurns {
    pace: RefCell<DialogPace>,
    turn: Cell<DialogTurn>,
}

impl DialogTurns {
    pub fn may_ask(&self) -> bool {
        self.turn.get().is_free() && self.pace.borrow().allows_one_more()
    }

    pub fn hear_a_question(
        &self,
        now: Instant,
    ) {
        if self.turn.get().is_free() {
            self.pace.borrow_mut().hears_a_question(now);
        }
    }

    pub fn take(&self) {
        self.pace.borrow_mut().shows_one();
        self.turn.set(DialogTurn::Taken);
    }

    pub fn give_back(
        &self,
        now: Instant,
    ) {
        self.pace.borrow_mut().answered(now);
        self.turn.set(self.turn.get().given_back());
    }

    pub fn end(&self) {
        self.turn.set(DialogTurn::Over);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_shown(
        turns: &DialogTurns,
        now: Instant,
    ) -> bool {
        turns.hear_a_question(now);
        let may_ask = turns.may_ask();
        if may_ask {
            turns.take();
        }
        may_ask
    }

    #[test]
    fn a_page_has_one_dialog_at_a_time_and_three_in_a_row() {
        let (turns, now) = (DialogTurns::default(), Instant::now());
        let asked = [(); 4].map(|()| {
            let first = is_shown(&turns, now);
            let beside_it = is_shown(&turns, now);
            turns.give_back(now);
            (first, beside_it)
        });
        let shown = (true, false);
        assert_eq!(asked, [shown, shown, shown, (false, false)]);
    }

    #[test]
    fn a_page_that_went_asks_nothing_any_more() {
        let (turns, now) = (DialogTurns::default(), Instant::now());
        assert!(is_shown(&turns, now));
        turns.end();
        turns.give_back(now);
        assert!(!is_shown(&turns, now));
    }
}
