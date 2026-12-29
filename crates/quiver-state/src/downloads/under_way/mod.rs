mod ended_run;
mod pace;
mod run_under_way;

use std::collections::{BTreeMap, BTreeSet};

pub use ended_run::EndedRun;
pub use run_under_way::RunUnderWay;

use crate::domain::{DownloadVerb, LastReturn, RuntimeUpdate};

const INSTALL_RUN: &str = "_install";
const LONGEST_HISTORY: usize = 50;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnderWay {
    pub runs: BTreeMap<String, RunUnderWay>,
    pub ended: Vec<EndedRun>,
    returns: BTreeMap<String, LastReturn>,
    heard_since: BTreeSet<String>,
}

impl UnderWay {
    pub fn hear(
        &mut self,
        update: &RuntimeUpdate,
        now_ms: i64,
    ) {
        self.heard_since.insert(update.namespace.clone());
        self.follow(update, now_ms);
    }

    fn follow(
        &mut self,
        update: &RuntimeUpdate,
        now_ms: i64,
    ) {
        let row = &update.namespace;
        let before = self.runs.remove(row);
        let goes_on = before.as_ref().is_some_and(|run| run.goes_on_in(update));
        match (before, &update.active_run) {
            (Some(mut before), Some(run)) if goes_on => {
                before.go_on(run.clone(), now_ms);
                self.runs.insert(row.clone(), before);
            }
            (before, _) => {
                self.end(before, update.last_return.as_ref(), now_ms);
                let last = update.last_return.clone();
                let last = last.or_else(|| self.returns.get(row).cloned());
                let begun = RunUnderWay::begin(update, last, now_ms);
                self.runs.extend(begun.map(|run| (row.clone(), run)));
            }
        }
        if let Some(last) = &update.last_return {
            self.returns.insert(row.clone(), last.clone());
        }
    }

    fn end(
        &mut self,
        run: Option<RunUnderWay>,
        last: Option<&LastReturn>,
        now_ms: i64,
    ) {
        let Some(ended) = run.and_then(|run| run.end(last, now_ms)) else {
            return;
        };
        self.ended.insert(0, ended);
        self.ended.truncate(LONGEST_HISTORY);
    }

    pub fn begin_read(&mut self) {
        self.heard_since.clear();
    }

    pub fn read(
        &mut self,
        runtimes: &[RuntimeUpdate],
        now_ms: i64,
    ) {
        let heard = std::mem::take(&mut self.heard_since);
        let listed: BTreeSet<&str> = runtimes.iter().map(|it| it.namespace.as_str()).collect();
        self.runs
            .retain(|row, _| heard.contains(row) || listed.contains(row.as_str()));
        let unheard = runtimes.iter().filter(|it| !heard.contains(&it.namespace));
        for runtime in unheard {
            self.follow(runtime, now_ms);
        }
    }

    pub fn was_installed_beside(
        &self,
        row: &str,
        other: &str,
    ) -> bool {
        let is_installing = self
            .runs
            .get(row)
            .is_some_and(|run| run.verb == DownloadVerb::Install);
        let id_of = |last: &LastReturn| last.execution_id.clone();
        let of_other = self.return_of(other).and_then(id_of);
        let has_own_install = self
            .return_of(row)
            .is_some_and(|last| last.method == INSTALL_RUN && last.execution_id != of_other);
        is_installing || has_own_install
    }

    pub fn forget(
        &mut self,
        row: &str,
    ) {
        self.runs.remove(row);
        self.returns.remove(row);
    }

    pub fn clear_ended(&mut self) {
        self.ended.clear();
    }

    pub fn return_of(
        &self,
        row: &str,
    ) -> Option<&LastReturn> {
        self.returns.get(row)
    }
}

#[cfg(test)]
mod tests;
