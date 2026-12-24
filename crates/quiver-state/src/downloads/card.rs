use super::{job_buttons, CardStage, DownloadFacts, HostDownloads, JobButton, JobStep};
use crate::domain::{ArrowEntry, DownloadJob, DownloadVerb};

#[derive(Debug, Clone, PartialEq)]
pub struct DownloadCard {
    pub job_id: String,
    pub namespace: String,
    pub name: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub verb: DownloadVerb,
    pub version: String,
    pub stage: CardStage,
    pub facts: DownloadFacts,
    pub step: Option<JobStep>,
    pub buttons: Vec<JobButton>,
    pub is_moving: bool,
}

pub(super) fn name_of(
    entry: Option<&ArrowEntry>,
    namespace: &str,
) -> String {
    let Some(entry) = entry else {
        let bare = crate::namespace::bare_namespace(namespace);
        return bare.rsplit('/').next().unwrap_or(bare).to_string();
    };
    entry.name.clone()
}

impl DownloadCard {
    pub fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
        entry: Option<&ArrowEntry>,
    ) -> Self {
        let paused = downloads.is_paused(job);
        let stage = CardStage::of(job, paused);
        let run = entry
            .and_then(|entry| entry.active_run.as_ref())
            .filter(|_| stage == CardStage::Installing);
        Self {
            job_id: job.id.clone(),
            namespace: job.namespace.clone(),
            name: name_of(entry, &job.namespace),
            icon: entry.and_then(|entry| entry.icon.clone()),
            banner: entry.and_then(|entry| entry.banner.clone()),
            verb: job.verb,
            version: job.target_ref.clone(),
            stage,
            facts: DownloadFacts::of(job, downloads.progress.as_ref(), paused),
            step: run.and_then(JobStep::of),
            buttons: job_buttons(job, paused),
            is_moving: downloads
                .moving
                .as_ref()
                .is_some_and(|moving| moving.job_id == job.id),
        }
    }
}
