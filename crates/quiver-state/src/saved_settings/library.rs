use std::collections::{BTreeMap, BTreeSet};

use super::{SavedHost, SavedSettings, SecretName};
use crate::domain::{DownloadJob, DownloadStage};
use crate::namespace::bare_namespace;

fn is_moving(
    job: &DownloadJob,
    arrow: &str,
) -> bool {
    let has_ended = matches!(
        job.stage,
        DownloadStage::Done | DownloadStage::Failed | DownloadStage::Cancelled
    );
    job.switch_to.is_some() && job.namespace == arrow && !has_ended
}

fn finished_switch(job: &DownloadJob) -> Option<(&str, &str)> {
    let to = job.switch_to.as_deref()?;
    (job.stage == DownloadStage::Done).then_some((job.namespace.as_str(), to))
}

fn versions_of(
    arrows: &BTreeSet<String>,
    bare: &str,
) -> BTreeSet<String> {
    arrows
        .iter()
        .filter(|arrow| bare_namespace(arrow) == bare)
        .cloned()
        .collect()
}

fn bare_names(arrows: &BTreeSet<String>) -> BTreeSet<String> {
    arrows
        .iter()
        .map(|arrow| bare_namespace(arrow).to_string())
        .collect()
}

fn the_only(arrows: &BTreeSet<String>) -> Option<&String> {
    arrows.first().filter(|_| arrows.len() == 1)
}

impl SavedSettings {
    pub(super) fn holds(
        &self,
        saved: &SavedHost,
        host: &str,
        arrow: &str,
    ) -> bool {
        let in_file = saved.arrows.get(arrow).is_some_and(|kept| !kept.is_empty());
        let belongs = |name: &SecretName| name.belongs_to(host, arrow);
        in_file || self.for_next_run.read(|kept| kept.keys().any(belongs))
    }

    fn forget_every_version(
        &self,
        host: &str,
        bare: &str,
    ) -> crate::Result<()> {
        let is_version = |arrow: &str| bare_namespace(arrow) == bare;
        self.change_host(host, |saved| {
            let (gone, kept) = std::mem::take(&mut saved.arrows)
                .into_iter()
                .partition(|(arrow, _)| is_version(arrow));
            saved.arrows = kept;
            saved.held.retain(|arrow| !is_version(arrow));
            let gone: BTreeMap<_, _> = gone;
            for arrow in gone.into_values() {
                saved.discard(host, arrow);
            }
        })?;
        self.drop_for_next_run(|name| name.host == host && is_version(&name.arrow));
        Ok(())
    }

    fn clear_switch<'a>(
        &self,
        host: &str,
        missing: &'a BTreeSet<String>,
        new: &'a BTreeSet<String>,
    ) -> crate::Result<Option<(&'a str, &'a str)>> {
        let (Some(from), Some(to)) = (the_only(missing), the_only(new)) else {
            return Ok(None);
        };
        let is_taken = self.holds(&self.read_host(host)?, host, to);
        Ok((!is_taken).then_some((from, to)))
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
        bare: &str,
    ) -> crate::Result<()> {
        let there = versions_of(library, bare);
        if there.is_empty() {
            return self.forget_every_version(host, bare);
        }
        let saved = self.read_host(host)?;
        let missing = &versions_of(&saved.library, bare) - &there;
        let new = &(&there - &saved.library) - &saved.held;
        match self.clear_switch(host, &missing, &new)? {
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
        let Some((from, to)) = finished_switch(job) else {
            return Ok(());
        };
        let saved = self.read_host(host)?;
        let is_news = !saved.finished_switches.contains(&job.id);
        let has_left = saved.library.contains(from) && !library.contains(from);
        let has_values = self.holds(&saved, host, from);
        if is_news && has_left && has_values && library.contains(to) {
            return self.move_to(host, from, to);
        }
        Ok(())
    }

    fn follow_missing(
        &self,
        host: &str,
        library: &BTreeSet<String>,
        jobs: &[DownloadJob],
    ) -> crate::Result<BTreeSet<String>> {
        let saved = self.read_host(host)?;
        let is_on_its_way = |arrow: &&String| jobs.iter().any(|job| is_moving(job, arrow));
        let missing = &saved.library - library;
        let waiting: BTreeSet<String> = missing.iter().filter(is_on_its_way).cloned().collect();
        let undecided = bare_names(&waiting);
        for bare in &bare_names(&(&missing | &saved.held)) - &undecided {
            self.follow_versions(host, library, &bare)?;
        }
        for bare in &undecided {
            let beside = &versions_of(&missing, bare) - &waiting;
            self.hold_what_has_values(host, &beside)?;
        }
        Ok(waiting)
    }

    pub fn keep_library(
        &self,
        host: &str,
        library: &BTreeSet<String>,
        jobs: &[DownloadJob],
    ) -> crate::Result<()> {
        for job in jobs {
            self.follow_finished(host, library, job)?;
        }
        let waiting = self.follow_missing(host, library, jobs)?;
        let finished = jobs.iter().filter(|job| finished_switch(job).is_some());
        self.change_host(host, |saved| {
            saved.held = &saved.held - library;
            saved.library = library | &waiting;
            saved.finished_switches = finished.map(|job| job.id.clone()).collect();
        })
    }
}
