use std::collections::{BTreeMap, BTreeSet};

use super::clicks::Clicks;
use super::{ClosedRun, FailedTry, Tried, Turn};
use crate::namespace::bare_namespace;
use crate::observable::Store;

type OnHost = (String, String);

#[derive(Clone, Default)]
pub struct Tries {
    failed: Store<BTreeMap<OnHost, FailedTry>>,
    closed_runs: Store<BTreeMap<OnHost, BTreeSet<ClosedRun>>>,
    clicks: Clicks,
}

fn on_host(
    host: &str,
    arrow: &str,
) -> OnHost {
    (host.into(), arrow.into())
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
        self.failed.read(|failed| {
            let of_any_version = || failed.get(&on_host(host, bare_namespace(arrow)));
            let kept = failed.get(&on_host(host, arrow));
            kept.or_else(of_any_version).cloned()
        })
    }

    pub fn close(
        &self,
        host: &str,
        arrow: &str,
    ) {
        if self.failed(host, arrow).is_some() {
            self.failed.update(|failed| {
                failed.remove(&on_host(host, arrow));
                failed.remove(&on_host(host, bare_namespace(arrow)));
            });
        }
    }

    pub fn closed_runs(&self) -> &Store<BTreeMap<OnHost, BTreeSet<ClosedRun>>> {
        &self.closed_runs
    }

    pub fn closed_runs_of(
        &self,
        host: &str,
        arrow: &str,
    ) -> BTreeSet<ClosedRun> {
        self.closed_runs.read(|closed| {
            let of_the_arrow = closed.get(&on_host(host, arrow));
            of_the_arrow.cloned().unwrap_or_default()
        })
    }

    pub fn close_run(
        &self,
        host: &str,
        arrow: &str,
        run: &ClosedRun,
    ) {
        self.closed_runs.update(|closed| {
            let of_the_arrow = closed.entry(on_host(host, arrow)).or_default();
            of_the_arrow.insert(run.clone())
        });
    }

    pub(super) fn keep(
        &self,
        host: &str,
        failed: FailedTry,
    ) {
        let key = on_host(host, &failed.arrow);
        self.failed.update(|kept| kept.insert(key, failed));
    }

    pub(in crate::arrow_details) fn begin(
        &self,
        host: &str,
        arrow: &str,
        tried: Tried,
    ) -> Option<Turn> {
        let later = self.clicks.begin(host, arrow, &tried)?;
        self.close(host, arrow);
        Some(Turn {
            tries: self.clone(),
            host: host.into(),
            arrow: arrow.into(),
            tried,
            later,
        })
    }

    pub(super) fn forget(
        &self,
        turn: &Turn,
    ) {
        self.clicks.end(&turn.host, &turn.arrow, &turn.later);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::Action;
    use crate::arrow_details::tries::TryFailure;
    use crate::domain::LastReturn;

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
            ("local", STABLE, failed),
            ("local", NIGHTLY, None),
            ("local", "other", None),
            ("home-lab", STABLE, None),
        ] {
            assert_eq!(tries.failed(host, arrow), expected, "{host} {arrow}");
        }
    }

    #[test]
    fn closing_it_a_new_try_and_a_success_all_clear_it() {
        let closed = after_a_failed_start();
        closed.close("local", STABLE);
        assert_eq!(closed.failed("local", STABLE), None);

        let again = after_a_failed_start();
        let turn = again.begin("local", STABLE, Tried::Uninstall).unwrap();
        assert_eq!(again.failed("local", STABLE), None);
        turn.end(None);
        assert_eq!(again.failed("local", STABLE), None);
    }

    #[test]
    fn a_try_that_named_no_version_is_told_on_the_version_that_is_shown() {
        let tries = Tries::default();
        let turn = tries.begin("local", "game", start()).unwrap();
        turn.end(Some(refusal()));
        assert!(tries.failed("local", STABLE).is_some());
        drop(tries.begin("local", STABLE, start()).unwrap());
        for arrow in ["game", STABLE] {
            assert_eq!(tries.failed("local", arrow), None);
        }
    }

    #[test]
    fn every_run_that_was_closed_stays_closed() {
        let tries = Tries::default();
        let runs = ["_execute", "backup"].map(|method| {
            ClosedRun::of(&LastReturn {
                method: method.into(),
                ..LastReturn::default()
            })
        });
        for run in &runs {
            tries.close_run("local", STABLE, run);
        }
        assert_eq!(tries.closed_runs_of("local", STABLE), runs.into());
        for (host, arrow) in [("local", NIGHTLY), ("home-lab", STABLE)] {
            assert_eq!(tries.closed_runs_of(host, arrow), BTreeSet::new());
        }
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
    fn a_try_that_another_one_replaced_leaves_no_failure() {
        let tries = Tries::default();
        let first = tries.begin("local", STABLE, start()).unwrap();
        first.later.mark_sent();
        drop(tries.begin("local", STABLE, Tried::Action(Action::Stop)));
        let second = tries.begin("local", STABLE, start()).unwrap();
        second.end(None);
        first.end(Some(refusal()));
        assert_eq!(tries.failed("local", STABLE), None);
    }
}
