use std::collections::BTreeSet;

use crate::domain::{DownloadJob, DownloadStage, DownloadVerb};

fn finished_switch(job: &DownloadJob) -> Option<(&str, &str)> {
    let to = job.switch_to.as_deref()?;
    (job.stage == DownloadStage::Done).then_some((job.namespace.as_str(), to))
}

pub fn switching(jobs: &[DownloadJob]) -> BTreeSet<String> {
    jobs.iter()
        .filter(|job| job.switch_to.is_some() && job.stage.is_active())
        .map(|job| job.namespace.clone())
        .collect()
}

fn is_shown(
    from: &str,
    to: &str,
    library: &BTreeSet<String>,
) -> bool {
    !library.contains(from) && library.contains(to)
}

pub fn unseen_switch<'a>(
    known: &BTreeSet<String>,
    counted: &BTreeSet<String>,
    library: &BTreeSet<String>,
    job: &'a DownloadJob,
) -> Option<(&'a str, &'a str)> {
    let (from, to) = finished_switch(job)?;
    let is_news = known.contains(from) && !counted.contains(&job.id);
    (is_news && is_shown(from, to, library)).then_some((from, to))
}

pub fn finished_ids(jobs: &[DownloadJob]) -> BTreeSet<String> {
    jobs.iter()
        .filter(|job| finished_switch(job).is_some())
        .map(|job| job.id.clone())
        .collect()
}

fn shown_ids(
    library: &BTreeSet<String>,
    jobs: &[DownloadJob],
) -> BTreeSet<String> {
    jobs.iter()
        .filter(|job| finished_switch(job).is_some_and(|(from, to)| is_shown(from, to, library)))
        .map(|job| job.id.clone())
        .collect()
}

pub fn still_counted(
    counted: &BTreeSet<String>,
    library: &BTreeSet<String>,
    jobs: &[DownloadJob],
) -> BTreeSet<String> {
    let still_listed = counted & &finished_ids(jobs);
    &still_listed | &shown_ids(library, jobs)
}

pub(super) fn installed(jobs: &[DownloadJob]) -> BTreeSet<String> {
    let switched_to: BTreeSet<&str> = jobs
        .iter()
        .filter_map(|job| job.switch_to.as_deref())
        .collect();
    jobs.iter()
        .filter(|job| job.verb == DownloadVerb::Install && job.switch_to.is_none())
        .map(|job| job.namespace.clone())
        .filter(|arrow| !switched_to.contains(arrow.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use DownloadStage::{Cancelled, Done, Downloading, Failed, Installing, Queued};

    const STAGES: [DownloadStage; 6] = [Queued, Downloading, Installing, Done, Failed, Cancelled];

    fn arrows(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(ToString::to_string).collect()
    }

    fn switch(stage: DownloadStage) -> DownloadJob {
        DownloadJob {
            id: "j".into(),
            namespace: "a@v1".into(),
            switch_to: Some("a@v2".into()),
            stage,
            ..DownloadJob::default()
        }
    }

    fn install(stage: DownloadStage) -> DownloadJob {
        DownloadJob {
            switch_to: None,
            ..switch(stage)
        }
    }

    #[test]
    fn an_arrow_is_switching_until_its_job_has_ended() {
        let (one, none) = (arrows(&["a@v1"]), arrows(&[]));
        let found = STAGES.map(|stage| switching(&[switch(stage), install(stage)]));
        assert_eq!(
            found,
            [&one, &one, &one, &none, &none, &none].map(Clone::clone)
        );
        assert_eq!(switching(&[install(Queued)]), none);
    }

    #[test]
    fn a_finished_switch_counts_once_and_only_when_the_library_shows_it() {
        let (before, after) = (arrows(&["a@v1", "a@v3"]), arrows(&["a@v2", "a@v3"]));
        let (nothing, counted) = (arrows(&[]), arrows(&["j"]));
        let both = arrows(&["a@v1", "a@v2"]);
        let done = switch(Done);
        let seen = Some(("a@v1", "a@v2"));
        for (known, counted, library, job, expected) in [
            (&before, &nothing, &after, &done, seen),
            (&before, &counted, &after, &done, None),
            (&after, &nothing, &after, &done, None),
            (&before, &nothing, &both, &done, None),
            (&before, &nothing, &nothing, &done, None),
            (&before, &nothing, &after, &switch(Installing), None),
            (&before, &nothing, &after, &install(Done), None),
        ] {
            let found = unseen_switch(known, counted, library, job);
            assert_eq!(found, expected, "{known:?} {counted:?} {library:?} {job:?}");
        }
    }

    #[test]
    fn the_finished_switches_are_named_by_their_jobs() {
        let named = |id: &str, job: DownloadJob| DownloadJob {
            id: id.into(),
            ..job
        };
        let jobs = [
            named("done", switch(Done)),
            named("install", install(Done)),
            named("waiting", switch(Queued)),
        ];
        assert_eq!(finished_ids(&jobs), arrows(&["done"]));
    }

    #[test]
    fn a_finished_switch_is_shown_once_its_new_version_stands_alone() {
        let (one, none) = (arrows(&["j"]), arrows(&[]));
        for (library, job, expected) in [
            (arrows(&["a@v2"]), switch(Done), &one),
            (arrows(&["a@v1", "a@v2"]), switch(Done), &none),
            (none.clone(), switch(Done), &none),
            (arrows(&["a@v2"]), switch(Installing), &none),
            (arrows(&["a@v2"]), install(Done), &none),
        ] {
            assert_eq!(
                &shown_ids(&library, std::slice::from_ref(&job)),
                expected,
                "{job:?}"
            );
        }
    }

    #[test]
    fn a_counted_switch_stays_counted_while_its_job_is_listed() {
        let named = |id: &str| DownloadJob {
            id: id.into(),
            ..switch(Done)
        };
        let (new, old) = (arrows(&["a@v2"]), arrows(&["a@v1"]));
        let (nothing, seen) = (arrows(&[]), arrows(&["seen"]));
        for (counted, library, jobs, expected) in [
            (&seen, &old, vec![named("seen")], arrows(&["seen"])),
            (&seen, &old, vec![], arrows(&[])),
            (&nothing, &new, vec![named("new")], arrows(&["new"])),
            (&nothing, &old, vec![named("new")], arrows(&[])),
            (&seen, &new, vec![named("new")], arrows(&["new"])),
        ] {
            let found = still_counted(counted, library, &jobs);
            assert_eq!(found, expected, "{counted:?} {library:?} {jobs:?}");
        }
    }

    #[test]
    fn a_version_was_installed_when_only_an_install_job_names_it() {
        let new = |verb| DownloadJob {
            namespace: "a@v2".into(),
            verb,
            ..install(Done)
        };
        let one = arrows(&["a@v2"]);
        for (jobs, expected) in [
            (vec![new(DownloadVerb::Install)], one),
            (vec![new(DownloadVerb::Update)], arrows(&[])),
            (vec![new(DownloadVerb::Install), switch(Done)], arrows(&[])),
        ] {
            assert_eq!(installed(&jobs), expected, "{jobs:?}");
        }
    }
}
