use std::collections::{BTreeMap, BTreeSet};

use super::clicks::Clicks;
use super::{ClosedRun, FailedTry, Tried, Turn};
use crate::namespace::bare_namespace;
use crate::observable::Store;

type OnHost = (String, String);
pub(super) type FailedTries = BTreeMap<OnHost, FailedTry>;

#[derive(Clone, Default)]
pub struct Tries {
    failed: Store<FailedTries>,
    closed_runs: Store<BTreeMap<OnHost, BTreeSet<ClosedRun>>>,
    clicks: Clicks,
}

fn on_host(
    host: &str,
    arrow: &str,
) -> OnHost {
    (host.into(), arrow.into())
}

fn is_told_on(
    failed: &FailedTry,
    arrow: &str,
) -> bool {
    let names = [arrow, bare_namespace(arrow)];
    names.contains(&failed.shown_on.as_str()) || failed.acts_on == arrow
}

fn take_out(
    kept: &mut FailedTries,
    earlier: &FailedTries,
) {
    kept.retain(|on, failed| earlier.get(on) != Some(failed));
}

impl Tries {
    pub fn store(&self) -> &Store<FailedTries> {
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
            let tried = || {
                let mut kept = failed.iter();
                kept.find(|((on, _), failed)| on == host && failed.acts_on == arrow)
                    .map(|(_, failed)| failed)
            };
            kept.or_else(of_any_version).or_else(tried).cloned()
        })
    }

    pub(super) fn failed_before(
        &self,
        host: &str,
        arrow: &str,
    ) -> FailedTries {
        self.failed.read(|failed| {
            let failed = failed.iter();
            let told = failed.filter(|(on, failed)| on.0 == host && is_told_on(failed, arrow));
            told.map(|(on, failed)| (on.clone(), failed.clone()))
                .collect()
        })
    }

    pub(super) fn let_go(
        &self,
        earlier: &FailedTries,
    ) {
        if earlier.is_empty() {
            return;
        }
        self.failed.update(|kept| take_out(kept, earlier));
    }

    pub fn close(
        &self,
        host: &str,
        arrow: &str,
    ) {
        self.let_go(&self.failed_before(host, arrow));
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

    pub(super) fn keep_instead(
        &self,
        host: &str,
        earlier: &FailedTries,
        failed: FailedTry,
    ) {
        self.failed.update(|kept| {
            take_out(kept, earlier);
            kept.insert(on_host(host, &failed.shown_on), failed)
        });
    }

    pub(in crate::arrow_details) fn begin(
        &self,
        host: &str,
        arrow: &str,
        tried: Tried,
    ) -> Option<Turn> {
        let later = self.clicks.begin(host, arrow, &tried)?;
        Some(Turn {
            earlier: self.failed_before(host, arrow),
            tries: self.clone(),
            host: host.into(),
            shown_on: arrow.into(),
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
    use crate::arrow_details::tries::{TryEnd, TryFailure};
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
        turn.end(TryEnd::Failed(refusal()));
        tries
    }

    #[test]
    fn a_failed_try_is_kept_for_its_arrow_on_its_host() {
        let tries = after_a_failed_start();
        let failed = Some(FailedTry {
            shown_on: STABLE.into(),
            acts_on: STABLE.into(),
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
    fn an_earlier_failure_goes_when_it_is_closed_or_the_next_try_ends_it() {
        let later = TryFailure::OtherPlatform("linux/arm64".into());
        let kept = |tried: Tried, failure: TryFailure| {
            Some(FailedTry {
                shown_on: STABLE.into(),
                acts_on: STABLE.into(),
                tried,
                failure,
            })
        };
        for (end, expected) in [
            (TryEnd::Taken, None),
            (TryEnd::NotTaken, kept(start(), refusal())),
            (
                TryEnd::Failed(later.clone()),
                kept(Tried::Uninstall, later.clone()),
            ),
        ] {
            let tries = after_a_failed_start();
            let turn = tries.begin("local", STABLE, Tried::Uninstall).unwrap();
            assert_eq!(tries.failed("local", STABLE), kept(start(), refusal()));
            turn.end(end);
            assert_eq!(tries.failed("local", STABLE), expected);
            tries.close("local", STABLE);
            assert_eq!(tries.failed("local", STABLE), None);
        }
    }

    #[test]
    fn a_try_that_is_taken_leaves_a_failure_that_came_meanwhile() {
        let tries = after_a_failed_start();
        let stop = Tried::Action(Action::Stop);
        let turn = tries.begin("local", STABLE, stop).unwrap();
        let later = TryFailure::Refused("not now".into());
        let again = tries.begin("local", STABLE, start()).unwrap();
        again.end(TryEnd::Failed(later.clone()));
        turn.end(TryEnd::Taken);
        let kept = tries.failed("local", STABLE).map(|failed| failed.failure);
        assert_eq!(kept, Some(later));
    }

    #[test]
    fn a_try_that_named_no_version_is_told_on_the_version_that_is_shown() {
        let tries = Tries::default();
        let turn = tries.begin("local", "game", start()).unwrap();
        turn.end(TryEnd::Failed(refusal()));
        assert!(tries.failed("local", STABLE).is_some());
        let again = tries.begin("local", STABLE, start()).unwrap();
        again.end(TryEnd::Taken);
        for arrow in ["game", STABLE] {
            assert_eq!(tries.failed("local", arrow), None);
        }
    }

    #[test]
    fn a_try_of_a_picked_version_is_told_where_it_was_asked_and_on_that_version() {
        let after_a_picked_one_failed = || {
            let tries = Tries::default();
            let turn = tries.begin("local", NIGHTLY, start()).unwrap();
            turn.shown_on(STABLE).end(TryEnd::Failed(refusal()));
            tries
        };
        let kept = Some(FailedTry {
            shown_on: STABLE.into(),
            acts_on: NIGHTLY.into(),
            tried: start(),
            failure: refusal(),
        });
        let tries = after_a_picked_one_failed();
        for (host, arrow, expected) in [
            ("local", STABLE, kept.clone()),
            ("local", NIGHTLY, kept),
            ("local", "game@beta", None),
            ("home-lab", NIGHTLY, None),
        ] {
            assert_eq!(tries.failed(host, arrow), expected, "{host} {arrow}");
        }
        for arrow in [STABLE, NIGHTLY] {
            let tries = after_a_picked_one_failed();
            tries.close("local", arrow);
            assert_eq!(tries.failed("local", STABLE), None, "{arrow}");
            let tries = after_a_picked_one_failed();
            let turn = tries.begin("local", "game@beta", start()).unwrap();
            turn.shown_on(arrow).end(TryEnd::Taken);
            assert_eq!(tries.failed("local", STABLE), None, "{arrow}");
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
        second.end(TryEnd::Taken);
        first.end(TryEnd::Failed(refusal()));
        assert_eq!(tries.failed("local", STABLE), None);
    }
}
