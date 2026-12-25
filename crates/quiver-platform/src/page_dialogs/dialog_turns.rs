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
        self.turn.get().is_free()
    }

    #[must_use]
    pub fn take(
        &self,
        now: Instant,
    ) -> bool {
        if !self.may_ask() || !self.pace.borrow_mut().allows(now) {
            return false;
        }
        self.turn.set(DialogTurn::Taken);
        true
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

    #[test]
    fn a_page_has_one_dialog_at_a_time_and_three_in_a_row() {
        let (turns, now) = (DialogTurns::default(), Instant::now());
        let asked = [(); 4].map(|()| {
            let first = turns.take(now);
            let beside_it = turns.take(now);
            turns.give_back(now);
            (first, beside_it)
        });
        let shown = (true, false);
        assert_eq!(asked, [shown, shown, shown, (false, false)]);
    }

    #[test]
    fn a_page_that_went_asks_nothing_any_more() {
        let (turns, now) = (DialogTurns::default(), Instant::now());
        assert!(turns.take(now));
        turns.end();
        turns.give_back(now);
        assert!(!turns.take(now));
    }
}
