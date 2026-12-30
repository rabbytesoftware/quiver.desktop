use std::sync::atomic::{AtomicBool, Ordering};

use futures_util::FutureExt as _;
use tokio::sync::Notify;

use crate::manager::Sight;

#[derive(Default)]
pub(super) struct Hints {
    given: Notify,
    has_woken: AtomicBool,
    waits_unseen: AtomicBool,
}

impl Hints {
    pub fn doubt(&self) {
        self.given.notify_one();
    }

    pub fn woke(&self) {
        self.has_woken.store(true, Ordering::SeqCst);
        self.given.notify_one();
    }

    pub fn shown(&self) {
        if self.waits_unseen.load(Ordering::SeqCst) {
            self.given.notify_one();
        }
    }

    pub async fn come(&self) {
        self.given.notified().await;
    }

    pub fn drop_older(&self) {
        let _dropped = self.come().now_or_never();
    }

    pub fn take_woken(&self) -> bool {
        self.has_woken.swap(false, Ordering::SeqCst)
    }

    pub fn is_seen(
        &self,
        sight: &Sight,
    ) -> bool {
        self.waits_unseen.store(true, Ordering::SeqCst);
        let is_seen = sight();
        self.waits_unseen.store(!is_seen, Ordering::SeqCst);
        is_seen
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn has_come(hints: &Hints) -> bool {
        hints.come().now_or_never().is_some()
    }

    #[test]
    fn a_window_that_shows_is_a_hint_only_while_none_was_seen() {
        let hints = Hints::default();
        for is_seen in [true, false, true] {
            assert_eq!(
                hints.is_seen(&(Arc::new(move || is_seen) as Sight)),
                is_seen
            );
            hints.shown();
            assert_eq!(has_come(&hints), !is_seen);
        }
    }

    #[test]
    fn a_window_that_shows_while_it_is_looked_for_is_not_missed() {
        let hints = Arc::new(Hints::default());
        let showing = Arc::clone(&hints);
        let sight: Sight = Arc::new(move || {
            showing.shown();
            false
        });
        assert!(!hints.is_seen(&sight));
        assert!(has_come(&hints));
    }

    #[test]
    fn waking_is_a_hint_that_is_remembered_once() {
        let hints = Hints::default();
        hints.woke();
        hints.drop_older();
        assert!(!has_come(&hints));
        assert_eq!([hints.take_woken(), hints.take_woken()], [true, false]);
    }
}
