use std::cell::RefCell;

use crate::surfaces::layers::late::Late;

thread_local! {
    static NESTED: RefCell<Vec<Vec<Late>>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn open_level() {
    NESTED.with(|levels| levels.borrow_mut().push(Vec::new()));
}

pub(crate) fn close_level() -> Vec<Late> {
    let mut nested = NESTED
        .with(|levels| levels.borrow_mut().pop())
        .unwrap_or_default();
    nested.sort_by_key(|late| late.priority);
    nested
}

pub(crate) fn hold(late: Late) -> Option<Late> {
    NESTED.with(|levels| {
        let mut levels = levels.borrow_mut();
        let Some(level) = levels.last_mut() else {
            return Some(late);
        };
        level.push(late);
        None
    })
}
