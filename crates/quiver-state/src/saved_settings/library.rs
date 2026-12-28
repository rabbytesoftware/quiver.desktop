use std::collections::{BTreeMap, BTreeSet};

use super::{hold, SavedHost, SavedSettings};
use crate::domain::DownloadJob;
use crate::namespace::bare_namespace;
use crate::version_switch::{
    bare_names, finished_ids, guessed_switch, still_counted, switching, unseen_switch, versions_of,
};

impl SavedSettings {
    pub(super) fn holds(
        &self,
        saved: &SavedHost,
        host: &str,
        arrow: &str,
    ) -> bool {
        self.unsaved
            .read(|unsaved| saved.has_values(unsaved, host, arrow))
    }

    fn forget_every_version(
        &self,
        host: &str,
        bare: &str,
    ) -> crate::Result<()> {
        let is_version = |arrow: &str| bare_namespace(arrow) == bare;
        let writing = hold(&self.writing);
        self.departures.count(host, bare);
        self.change_if_listed(&writing, host, |saved, unsaved| {
            unsaved.forget(|name| name.host == host && is_version(&name.arrow));
            let (gone, kept) = std::mem::take(&mut saved.arrows)
                .into_iter()
                .partition(|(arrow, _)| is_version(arrow));
            saved.arrows = kept;
            saved.held.retain(|arrow| !is_version(arrow));
            let gone: BTreeMap<_, _> = gone;
            for arrow in gone.into_values() {
                saved.discard(host, arrow);
            }
        })
    }

    fn count_departures(
        &self,
        host: &str,
        gone: &BTreeSet<String>,
    ) {
        let _writing = hold(&self.writing);
        for arrow in gone {
            self.departures.count(host, arrow);
        }
    }

    fn hold_what_has_values(
        &self,
        host: &str,
        missing: &BTreeSet<String>,
    ) -> crate::Result<()> {
        let saved = self.read_host(host)?;
        let with_values = missing
            .iter()
            .filter(|arrow| self.holds(&saved, host, arrow))
            .cloned();
        let held: Vec<String> = with_values.collect();
        self.change_host(host, |saved| saved.held.extend(held))
    }

    fn follow_versions(
        &self,
        host: &str,
        library: &BTreeSet<String>,
        jobs: &[DownloadJob],
        bare: &str,
    ) -> crate::Result<()> {
        let there = versions_of(library, bare);
        if there.is_empty() {
            return self.forget_every_version(host, bare);
        }
        let saved = self.read_host(host)?;
        let missing = &versions_of(&saved.library, bare) - &there;
        let came = &(&there - &saved.library) - &saved.held;
        let is_free = |to: &str| !self.holds(&saved, host, to);
        match guessed_switch(&missing, &came, jobs).filter(|(_, to)| is_free(to)) {
            Some((from, to)) => self.move_to(host, from, to),
            None => self.hold_what_has_values(host, &missing),
        }
    }

    fn follow_finished(
        &self,
        host: &str,
        library: &BTreeSet<String>,
        job: &DownloadJob,
    ) -> crate::Result<()> {
        let saved = self.read_host(host)?;
        match unseen_switch(&saved.library, &saved.finished_switches, library, job) {
            Some((from, to)) => self.move_to(host, from, to),
            None => Ok(()),
        }
    }

    fn follow_missing(
        &self,
        host: &str,
        library: &BTreeSet<String>,
        jobs: &[DownloadJob],
        waiting: &BTreeSet<String>,
    ) -> crate::Result<()> {
        let saved = self.read_host(host)?;
        let missing = &saved.library - library;
        let undecided = bare_names(waiting);
        for bare in &bare_names(&(&missing | &saved.held)) - &undecided {
            self.follow_versions(host, library, jobs, &bare)?;
        }
        for bare in &undecided {
            let beside = &versions_of(&missing, bare) - waiting;
            self.hold_what_has_values(host, &beside)?;
        }
        Ok(())
    }

    pub fn count_switches(
        &self,
        host: &str,
        jobs: &[DownloadJob],
    ) -> crate::Result<()> {
        self.change_host(host, |saved| {
            saved.finished_switches = still_counted(&saved.finished_switches, &saved.library, jobs);
        })
    }

    fn follow_taken_back(
        &self,
        host: &str,
        library: &BTreeSet<String>,
    ) -> crate::Result<()> {
        let mut writing = hold(&self.writing);
        let has_left = |(on, arrow): &(String, String)| on == host && !library.contains(arrow);
        let (gone, waiting) = std::mem::take(&mut writing.taken_back)
            .into_iter()
            .partition(has_left);
        writing.taken_back = waiting;
        let gone: BTreeSet<_> = gone;
        for (_, arrow) in &gone {
            self.leave_library(&writing, host, arrow)?;
        }
        Ok(())
    }

    pub fn keep_library(
        &self,
        host: &str,
        library: &BTreeSet<String>,
        jobs: &[DownloadJob],
    ) -> crate::Result<()> {
        self.follow_taken_back(host, library)?;
        for job in jobs {
            self.follow_finished(host, library, job)?;
        }
        let missing = &self.read_host(host)?.library - library;
        let waiting = &missing & &switching(jobs);
        self.count_departures(host, &(&missing - &waiting));
        self.follow_missing(host, library, jobs, &waiting)?;
        self.change_host(host, |saved| {
            saved.held = &saved.held - library;
            saved.library = library | &waiting;
            saved.finished_switches = finished_ids(jobs);
        })
    }
}

#[cfg(test)]
mod tests;
