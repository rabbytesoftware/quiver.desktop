use std::collections::{BTreeMap, BTreeSet};

use super::clicks::Clicks;
use super::{ClosedRun, Tried, Turn};
use crate::observable::Store;

type OnHost = (String, String);

#[derive(Clone, Default)]
pub struct Tries {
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

    pub fn closed_runs_on(
        &self,
        host: &str,
    ) -> BTreeMap<String, BTreeSet<ClosedRun>> {
        self.closed_runs.read(|closed| {
            let of_the_host = closed.iter().filter(|((on, _), _)| on == host);
            let by_arrow = of_the_host.map(|((_, arrow), runs)| (arrow.clone(), runs.clone()));
            by_arrow.collect()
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

    pub(in crate::arrow_details) fn begin(
        &self,
        host: &str,
        arrow: &str,
        tried: &Tried,
    ) -> Option<Turn> {
        let later = self.clicks.begin(host, arrow, tried)?;
        Some(Turn {
            clicks: self.clicks.clone(),
            host: host.into(),
            arrow: arrow.into(),
            later,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::Action;
    use crate::domain::LastReturn;

    const STABLE: &str = "game@stable";
    const NIGHTLY: &str = "game@nightly";

    fn start() -> Tried {
        Tried::Action(Action::Start)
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
        let first = tries.begin("local", STABLE, &start());
        for (host, arrow, tried, is_free) in [
            ("local", STABLE, start(), false),
            ("local", STABLE, Tried::Action(Action::Restart), false),
            ("local", STABLE, Tried::Action(Action::Stop), true),
            ("local", NIGHTLY, start(), true),
            ("home-lab", STABLE, start(), true),
        ] {
            let turn = tries.begin(host, arrow, &tried);
            assert_eq!(turn.is_some(), is_free, "{host} {arrow} {tried:?}");
        }
        drop(first);
        assert!(tries.begin("local", STABLE, &start()).is_some());
    }
}
