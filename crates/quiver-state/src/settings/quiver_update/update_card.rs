use std::collections::BTreeSet;

use super::{update_rows, ReadRow, Release, RowReads, UpdateFacts, UpdateRows};
use crate::arrow_details::invoke::{ActionFailure, StartAnswer};
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{ArrowDetail, ArrowEntry, ArrowState, LastReturn, Outcome};
use crate::downloads::HostDownloads;
use crate::Result;

const UPDATE_RUN: &str = "_update";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCard {
    pub entry: Option<ArrowEntry>,
    pub available: Option<Release>,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub has_check_failed: bool,
    pub reads: RowReads,
    shown: Option<String>,
    is_run_closed: bool,
    problem: Option<String>,
    read_for: Option<(ArrowState, String)>,
    seen_version: String,
    is_offer_older: bool,
    has_found_nothing: bool,
    is_updating: bool,
    has_run_since_click: bool,
    run_at_click: Option<LastReturn>,
}

impl UpdateCard {
    pub fn after(
        self,
        other: &Self,
    ) -> Self {
        Self {
            reads: self.reads.after(&other.reads),
            ..self
        }
    }

    pub fn while_it_is_away(self) -> Self {
        Self {
            read_for: None,
            is_check_sent: false,
            has_found_nothing: false,
            ..self
        }
    }

    pub fn row(&self) -> Option<&str> {
        self.shown.as_deref()
    }

    pub fn show(
        &mut self,
        entry: Option<ArrowEntry>,
    ) -> Option<String> {
        let namespace = entry.as_ref().map(|entry| entry.namespace.clone());
        if namespace.is_some() {
            self.shown = namespace.clone();
        }
        let seen = entry
            .as_ref()
            .map(|entry| (entry.state, entry.version.clone()));
        self.entry = entry;
        if seen == self.read_for {
            return None;
        }
        self.end_what_the_row_outlived();
        self.read_for = seen;
        namespace
    }

    pub fn is_for(
        &self,
        namespace: &str,
    ) -> bool {
        self.shown.as_deref() == Some(namespace)
    }

    fn end_what_the_row_outlived(&mut self) {
        let Some(entry) = &self.entry else {
            return;
        };
        let is_updating = entry.state == ArrowState::Updating;
        let seen = &self.seen_version;
        let has_another_version =
            !seen.is_empty() && !entry.version.is_empty() && *seen != entry.version;
        if !entry.version.is_empty() {
            self.seen_version = entry.version.clone();
        }
        self.is_offer_older = true;
        if is_updating || has_another_version {
            self.has_check_failed = false;
        }
    }

    pub fn hear(
        &mut self,
        closed_runs: &BTreeSet<ClosedRun>,
        downloads: &HostDownloads,
    ) {
        let run = self
            .entry
            .as_ref()
            .and_then(|entry| entry.active_run.as_ref());
        let is_updating = run.is_some_and(|run| run.method == UPDATE_RUN);
        if is_updating && !self.is_updating {
            self.has_run_since_click = true;
            self.has_check_failed = false;
            self.reads.end_last_run();
        }
        self.is_updating = is_updating;
        let last = self.last_run();
        self.is_run_closed = last.is_some_and(|last| closed_runs.contains(&ClosedRun::of(last)));
        let failed = self.failed_run();
        let failed = failed.filter(|run| !downloads.awaits_reason_of(run));
        self.problem = failed.and_then(|run| downloads.printed.reason_of(run));
    }

    pub fn read(
        &mut self,
        number: u64,
        detail: Option<ArrowDetail>,
    ) {
        if !self.reads.is_newest(number) {
            return;
        }
        let row = detail.map(ReadRow::of);
        let before = self.reads.row().map(|row| row.commit.clone());
        let has_moved = row
            .as_ref()
            .is_some_and(|row| before.is_some_and(|commit| row.has_moved_from(&commit)));
        if has_moved {
            self.has_check_failed = false;
        }
        if let Some(row) = row.as_ref().filter(|_| has_moved || self.is_offer_older) {
            self.available = row.available.clone();
            self.is_offer_older = false;
        }
        self.reads.answered(row);
    }

    pub fn last_run(&self) -> Option<&LastReturn> {
        self.reads.row()?.last_run.as_ref()
    }

    pub fn begin_update(&mut self) {
        self.is_update_sent = true;
        self.has_run_since_click = false;
        let entry = self.entry.as_ref();
        self.run_at_click = entry.and_then(|entry| entry.last_return.clone());
    }

    pub fn begin_check(&mut self) {
        self.is_check_sent = true;
        self.has_found_nothing = false;
        self.has_check_failed = false;
    }

    pub fn found_nothing(&mut self) {
        self.has_found_nothing = true;
    }

    pub fn has_found_nothing(&self) -> bool {
        self.has_found_nothing
    }

    pub fn checked(
        &mut self,
        available: Option<Release>,
    ) {
        self.is_check_sent = false;
        self.has_found_nothing = false;
        self.available = available;
        self.is_offer_older = false;
        self.is_checked = true;
    }

    pub fn check_failed(&mut self) {
        self.is_check_sent = false;
        self.has_check_failed = true;
    }

    pub fn is_overtaken(
        &self,
        answer: &Result<StartAnswer>,
    ) -> bool {
        let Err(error) = answer else {
            return false;
        };
        self.has_run_since_click && ActionFailure::from(error).status.is_none()
    }

    pub fn answered(
        &mut self,
        answer: &Result<StartAnswer>,
    ) {
        self.is_update_sent = false;
        let known = self.run_at_click.take();
        if matches!(answer, Ok(StartAnswer::UpToDate)) {
            self.available = None;
            self.is_checked = true;
            self.has_check_failed = false;
        }
        if !Self::has_begun(answer) {
            return;
        }
        self.has_check_failed = false;
        if let Some(known) = known {
            self.reads.end(&known);
        }
    }

    pub fn has_begun(answer: &Result<StartAnswer>) -> bool {
        matches!(answer, Ok(StartAnswer::Sent | StartAnswer::UnderWay))
    }

    pub fn rows(&self) -> Option<UpdateRows> {
        let entry = self.entry.as_ref()?;
        let row = self.reads.row();
        let commit = row.map(|row| row.commit.as_str());
        let installed = Release::at(&entry.version, commit.unwrap_or_default());
        Some(update_rows(&UpdateFacts {
            installed: &installed,
            available: self.available.as_ref(),
            state: entry.state,
            is_checked: self.is_checked || row.is_some(),
            is_update_sent: self.is_update_sent,
            is_check_sent: self.is_check_sent,
            has_check_failed: self.has_check_failed,
            problem: self
                .problem
                .as_deref()
                .filter(|_| self.failed_run().is_some()),
        }))
    }

    pub fn failed_run(&self) -> Option<&LastReturn> {
        let is_detached = self.entry.as_ref()?.state == ArrowState::Detached;
        let last = self.last_run()?;
        let is_over = self.is_run_closed || self.reads.is_over(last);
        let has_failed = last.outcome == Outcome::Failed && last.method == UPDATE_RUN;
        (has_failed && !is_over && !is_detached).then_some(last)
    }
}

#[cfg(test)]
mod tests;
