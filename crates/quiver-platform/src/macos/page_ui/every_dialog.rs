use std::cell::RefCell;
use std::rc::{Rc, Weak};

use super::dialogs::Dialogs;

thread_local! {
    static EVERY: RefCell<Vec<Weak<Dialogs>>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn remember(dialogs: &Rc<Dialogs>) {
    EVERY.with_borrow_mut(|every| {
        every.retain(|known| known.strong_count() > 0);
        every.push(Rc::downgrade(dialogs));
    });
}

pub(in super::super) fn end_every_dialog() {
    let every = EVERY.with_borrow(Clone::clone);
    for dialogs in every.iter().filter_map(Weak::upgrade) {
        dialogs.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PageSpeaker;

    #[test]
    fn the_dialogs_of_every_page_end_and_a_page_that_went_is_forgotten() {
        let pages = [(); 3].map(|()| Dialogs::of(PageSpeaker::default()));
        let [gone, one, other] = pages;
        drop(gone);
        end_every_dialog();
        assert_eq!([one.may_ask(), other.may_ask()], [false, false]);

        let later = Dialogs::of(PageSpeaker::default());
        assert!(later.may_ask());
        assert_eq!(EVERY.with_borrow(Vec::len), 3);
    }
}
