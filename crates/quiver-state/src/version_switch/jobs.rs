use std::collections::BTreeSet;

use crate::domain::{DownloadJob, DownloadStage};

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

pub fn unseen_switch<'a>(
    known: &BTreeSet<String>,
    counted: &BTreeSet<String>,
    library: &BTreeSet<String>,
    job: &'a DownloadJob,
) -> Option<(&'a str, &'a str)> {
    let (from, to) = finished_switch(job)?;
    let is_news = !counted.contains(&job.id);
    let has_left = known.contains(from) && !library.contains(from);
    (is_news && has_left && library.contains(to)).then_some((from, to))
}

pub fn finished_ids(jobs: &[DownloadJob]) -> BTreeSet<String> {
    jobs.iter()
        .filter(|job| finished_switch(job).is_some())
        .map(|job| job.id.clone())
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
}
