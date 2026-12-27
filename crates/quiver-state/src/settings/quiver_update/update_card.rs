use std::collections::BTreeSet;

use super::{update_rows, NewestJob, ReadRow, Release, RowReads, UpdateFacts, UpdateRows};
use crate::arrow_details::invoke::{ActionFailure, StartAnswer};
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{ArrowDetail, ArrowEntry, ArrowState, LastReturn, Outcome};
use crate::downloads::HostDownloads;
use crate::i18n::Translator;
use crate::{Error, Result};

const UPDATE_RUN: &str = "_update";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCard {
    pub entry: Option<ArrowEntry>,
    pub available: Option<Release>,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub update_error: Option<ActionFailure>,
    pub check_error: Option<ActionFailure>,
    pub newest_job: NewestJob,
    pub reads: RowReads,
    shown: Option<String>,
    last_begun: u64,
    is_run_closed: bool,
    read_for: Option<(ArrowState, String)>,
    seen_version: String,
    is_offer_older: bool,
    has_found_nothing: bool,
    was_queue_read: bool,
    has_job_since_click: bool,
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
        let has_come_ahead = entry.state == ArrowState::Outdated && self.available.is_none();
        self.is_offer_older |= has_another_version || has_come_ahead;
        if is_updating || has_another_version {
            self.forget_errors();
        }
    }

    pub fn hear(
        &mut self,
        read: Option<&HostDownloads>,
        closed_runs: &BTreeSet<ClosedRun>,
        name_of: impl Fn(&str) -> Option<String>,
        tr: &Translator,
    ) {
        let Some(entry) = &self.entry else {
            self.newest_job = NewestJob::NoneOfTheRow;
            return;
        };
        let nothing_read = HostDownloads::default();
        let downloads = read.unwrap_or(&nothing_read);
        let newest = downloads.latest_job(&entry.namespace);
        let last_begun = downloads.heard.last_begun(&entry.namespace);
        let has_begun = last_begun > self.last_begun;
        let is_active = newest.is_some_and(|job| job.stage.is_active());
        let has_newer_job = has_begun && (is_active || self.was_queue_read);
        if let Some(newest) = newest {
            self.reads.end_runs_but_that_of(&newest.id);
        }
        if has_begun && self.was_queue_read {
            self.reads.end_the_run_without_a_job();
        }
        self.last_begun = last_begun;
        self.newest_job = NewestJob::of(entry, downloads, name_of, tr);
        self.is_run_closed = self.last_run().is_some_and(|last| {
            let job = last.job_id.as_ref();
            let is_job_closed = job.is_some_and(|job| downloads.closed_failures.contains(job));
            is_job_closed || closed_runs.contains(&ClosedRun::of(last))
        });
        if has_newer_job {
            self.has_job_since_click = true;
            self.forget_errors();
        }
        self.was_queue_read = read.is_some();
    }

    pub fn has_failed_since(
        &self,
        before: &Self,
    ) -> bool {
        let job = |card: &Self| {
            let failed = card.newest_job.failed_update();
            failed.map(|failed| failed.job.clone())
        };
        job(self).is_some() && job(self) != job(before)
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
            self.forget_errors();
        }
        if let Some(row) = row.as_ref().filter(|_| has_moved || self.is_offer_older) {
            self.available = row.available.clone();
            self.is_offer_older = false;
        }
        self.reads.answered(row, self.newest_job.failed_update());
    }

    pub fn last_run(&self) -> Option<&LastReturn> {
        self.reads.row()?.last_run.as_ref()
    }

    pub fn begin_update(&mut self) {
        self.is_update_sent = true;
        self.has_job_since_click = false;
        let entry = self.entry.as_ref();
        self.run_at_click = entry.and_then(|entry| entry.last_return.clone());
    }

    pub fn begin_check(&mut self) {
        self.is_check_sent = true;
        self.has_found_nothing = false;
        self.forget_errors();
    }

    pub fn found_nothing(&mut self) {
        self.has_found_nothing = true;
    }

    pub fn has_found_nothing(&self) -> bool {
        self.has_found_nothing
    }

    pub fn checked(
        &mut self,
        found: std::result::Result<Option<Release>, ActionFailure>,
    ) {
        self.is_check_sent = false;
        self.has_found_nothing = false;
        match found {
            Ok(available) => {
                self.available = available;
                self.is_offer_older = false;
                self.is_checked = true;
            }
            Err(failure) => self.check_error = Some(failure),
        }
    }

    pub fn answered(
        &mut self,
        answer: &Result<StartAnswer>,
    ) {
        self.is_update_sent = false;
        let is_replaced = matches!(answer, Err(Error::Replaced { .. }));
        let is_told_here = Self::is_all_told(answer) && !is_replaced;
        if Self::has_begun(answer) || is_told_here {
            self.forget_errors();
        }
        let known = self.run_at_click.take();
        if let Some(known) = known.filter(|_| Self::has_begun(answer)) {
            self.reads.end(&known);
        }
        let error = Self::error_of(answer);
        let has_no_status = error.as_ref().is_some_and(|error| error.status.is_none());
        let is_lost = answer.is_err() && has_no_status;
        if let Some(error) = error.filter(|_| !(is_lost && self.has_job_since_click)) {
            self.update_error = Some(error);
        }
        if matches!(answer, Ok(StartAnswer::UpToDate)) {
            self.available = None;
            self.is_checked = true;
        }
    }

    fn error_of(answer: &Result<StartAnswer>) -> Option<ActionFailure> {
        match answer {
            Ok(StartAnswer::ReleaseFailed(failure)) => Some(ActionFailure {
                status: None,
                message: failure.detail.clone(),
            }),
            Ok(_) | Err(Error::Replaced { .. }) => None,
            Err(error) => Some(error.into()),
        }
    }

    pub fn has_begun(answer: &Result<StartAnswer>) -> bool {
        matches!(answer, Ok(StartAnswer::Sent | StartAnswer::UnderWay))
    }

    pub fn is_all_told(answer: &Result<StartAnswer>) -> bool {
        matches!(
            answer,
            Err(_) | Ok(StartAnswer::UpToDate | StartAnswer::ReleaseFailed(_))
        )
    }

    pub fn rows(&self) -> Option<UpdateRows> {
        let entry = self.entry.as_ref()?;
        let row = self.reads.row();
        let commit = row.map(|row| row.commit.as_str());
        let known_by_row = || row.filter(|_| !self.is_checked)?.available.as_ref();
        let installed = Release::at(&entry.version, commit.unwrap_or_default());
        Some(update_rows(&UpdateFacts {
            installed: &installed,
            available: self.available.as_ref().or_else(known_by_row),
            reads: &self.reads,
            state: entry.state,
            is_checked: self.is_checked || row.is_some(),
            is_update_sent: self.is_update_sent,
            is_check_sent: self.is_check_sent,
            update_error: self.update_error.as_ref(),
            check_error: self.check_error.as_ref(),
            newest_job: &self.newest_job,
            failed_run: self.failed_run(),
        }))
    }

    pub fn failed_run(&self) -> Option<&LastReturn> {
        let is_detached = self.entry.as_ref()?.state == ArrowState::Detached;
        let last = self.last_run()?;
        let is_over = self.is_run_closed || self.reads.is_over(last);
        let has_failed = last.outcome == Outcome::Failed && last.method == UPDATE_RUN;
        (has_failed && !is_over && !is_detached).then_some(last)
    }

    fn forget_errors(&mut self) {
        self.update_error = None;
        self.check_error = None;
    }
}

#[cfg(test)]
mod tests;
