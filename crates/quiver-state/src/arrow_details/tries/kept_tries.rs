use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::clicks::Clicks;
use super::{FailedTry, Tried, Turn};
use crate::namespace::bare_namespace;
use crate::observable::Store;

type OnHost = (String, String);

#[derive(Clone, Default)]
pub struct Tries {
    failed: Store<BTreeMap<OnHost, FailedTry>>,
    under_way: Arc<Mutex<HashSet<(String, String, Tried)>>>,
    clicks: Clicks,
}

fn on_host(
    host: &str,
    arrow: &str,
) -> OnHost {
    (host.into(), bare_namespace(arrow).into())
}

impl Tries {
    pub fn store(&self) -> &Store<BTreeMap<OnHost, FailedTry>> {
        &self.failed
    }

    pub fn failed(
        &self,
        host: &str,
        arrow: &str,
    ) -> Option<FailedTry> {
        self.failed
            .read(|failed| failed.get(&on_host(host, arrow)).cloned())
    }

    pub fn close(
        &self,
        host: &str,
        arrow: &str,
    ) {
        if self.failed(host, arrow).is_some() {
            self.failed
                .update(|failed| failed.remove(&on_host(host, arrow)));
        }
    }

    pub(super) fn keep(
        &self,
        host: &str,
        failed: FailedTry,
    ) {
        let key = on_host(host, &failed.arrow);
        self.failed.update(|kept| kept.insert(key, failed));
    }

    fn under_way(&self) -> MutexGuard<'_, HashSet<(String, String, Tried)>> {
        self.under_way
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(in crate::arrow_details) fn begin(
        &self,
        host: &str,
        arrow: &str,
        tried: Tried,
    ) -> Option<Turn> {
        let sends = tried.sends();
        let last_click = self.clicks.click(host, arrow, &sends);
        let is_first = self.under_way().insert((host.into(), arrow.into(), sends));
        if !is_first {
            return None;
        }
        self.close(host, arrow);
        Some(Turn {
            tries: self.clone(),
            host: host.into(),
            arrow: arrow.into(),
            tried,
            last_click,
        })
    }

    pub(super) fn is_over(
        &self,
        turn: &Turn,
    ) {
        let same = (turn.host.clone(), turn.arrow.clone(), turn.tried.sends());
        self.under_way().remove(&same);
    }
}

#[cfg(test)]
mod tests {
    use futures_util::future::FutureExt;

    use super::*;
    use crate::arrow_details::banner::Action;
    use crate::arrow_details::tries::TryFailure;

    const STABLE: &str = "game@stable";
    const NIGHTLY: &str = "game@nightly";

    fn start() -> Tried {
        Tried::Action(Action::Start)
    }

    fn refusal() -> TryFailure {
        TryFailure::Refused("no".into())
    }

    fn after_a_failed_start() -> Tries {
        let tries = Tries::default();
        let turn = tries.begin("local", STABLE, start()).unwrap();
        turn.end(Some(refusal()));
        tries
    }

    #[test]
    fn a_failed_try_is_kept_for_its_arrow_on_its_host() {
        let tries = after_a_failed_start();
        let failed = Some(FailedTry {
            arrow: STABLE.into(),
            tried: start(),
            failure: refusal(),
        });
        for (host, arrow, expected) in [
            ("local", STABLE, failed.clone()),
            ("local", "game", failed),
            ("local", "other", None),
            ("home-lab", STABLE, None),
        ] {
            assert_eq!(tries.failed(host, arrow), expected, "{host} {arrow}");
        }
    }

    #[test]
    fn closing_it_a_new_try_and_a_success_all_clear_it() {
        let closed = after_a_failed_start();
        closed.close("local", "game");
        assert_eq!(closed.failed("local", STABLE), None);

        let again = after_a_failed_start();
        let turn = again.begin("local", NIGHTLY, Tried::Uninstall).unwrap();
        assert_eq!(again.failed("local", STABLE), None);
        turn.end(None);
        assert_eq!(again.failed("local", STABLE), None);
    }

    #[test]
    fn the_same_thing_is_never_under_way_twice() {
        let tries = Tries::default();
        let first = tries.begin("local", STABLE, start());
        for (host, arrow, tried, is_free) in [
            ("local", STABLE, start(), false),
            ("local", STABLE, Tried::Action(Action::Restart), false),
            ("local", STABLE, Tried::Action(Action::Stop), true),
            ("local", NIGHTLY, start(), true),
            ("home-lab", STABLE, start(), true),
        ] {
            let turn = tries.begin(host, arrow, tried.clone());
            assert_eq!(turn.is_some(), is_free, "{host} {arrow} {tried:?}");
        }
        drop(first);
        assert!(tries.begin("local", STABLE, start()).is_some());
    }

    #[test]
    fn a_try_is_replaced_while_the_last_click_is_another_one() {
        let tries = Tries::default();
        let first = tries.begin("local", STABLE, start()).unwrap();
        for (host, arrow, tried, is_replaced) in [
            ("local", STABLE, start(), false),
            ("local", STABLE, Tried::Action(Action::Restart), false),
            ("local", NIGHTLY, Tried::Uninstall, false),
            ("home-lab", STABLE, Tried::Uninstall, false),
            ("local", STABLE, Tried::Action(Action::Stop), true),
            ("local", STABLE, start(), false),
            ("local", STABLE, Tried::Uninstall, true),
            ("local", STABLE, Tried::RemoveFromLibrary, true),
        ] {
            drop(tries.begin(host, arrow, tried.clone()));
            let found = first.is_replaced().now_or_never().is_some();
            assert_eq!(found, is_replaced, "{host} {arrow} {tried:?}");
            assert_eq!(first.is_last_click(), !is_replaced);
        }
    }
}
