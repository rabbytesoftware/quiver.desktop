use super::reorder::arrange;
use super::{share_of, DownloadCard, FinishedDownload, HostDownloads};
use crate::domain::{ArrowEntry, DownloadJob, DownloadStage};
use crate::page_state::PageState;
use crate::theme::{NamedArt, PageArt};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DownloadsPage {
    pub state: PageState,
    pub current: Option<DownloadCard>,
    pub waiting: Vec<DownloadCard>,
    pub finished: Vec<FinishedDownload>,
}

impl DownloadsPage {
    pub fn art(&self) -> NamedArt {
        let Some(card) = &self.current else {
            return NamedArt::Nothing;
        };
        NamedArt::Shown(PageArt {
            namespace: card.namespace.clone(),
            banner: card.tile.banner.clone(),
            icon: card.tile.icon.clone(),
        })
    }
}

fn first_in(
    jobs: &[DownloadJob],
    stage: DownloadStage,
) -> Option<&DownloadJob> {
    jobs.iter().find(|job| job.stage == stage)
}

fn current_job(downloads: &HostDownloads) -> Option<&DownloadJob> {
    let jobs = &downloads.jobs;
    let front = jobs.iter().find(|job| job.is_front());
    first_in(jobs, DownloadStage::Downloading)
        .or_else(|| front.filter(|job| job.stage == DownloadStage::Paused))
        .or_else(|| first_in(jobs, DownloadStage::Installing))
        .or(front)
}

pub fn current_share(downloads: &HostDownloads) -> Option<f32> {
    let job = current_job(downloads).filter(|job| job.stage != DownloadStage::Paused)?;
    Some(share_of(job.received, job.total).unwrap_or_default())
}

fn state_of(downloads: &HostDownloads) -> PageState {
    match (downloads.is_known, downloads.jobs.is_empty()) {
        (false, _) => PageState::unread(downloads.has_failed),
        (true, true) => PageState::Empty,
        (true, false) => PageState::Shown,
    }
}

pub fn downloads_page(
    downloads: &HostDownloads,
    row: impl Fn(&str) -> Option<ArrowEntry>,
) -> DownloadsPage {
    let card = |job: &DownloadJob| DownloadCard::of(job, downloads, &row);
    let jobs = &downloads.jobs;
    let current = current_job(downloads);
    let installing = jobs
        .iter()
        .filter(|job| job.stage == DownloadStage::Installing);
    let waiting = arrange(jobs, downloads.moving.as_ref());
    DownloadsPage {
        state: state_of(downloads),
        current: current.map(card),
        waiting: installing
            .chain(waiting)
            .filter(|job| current.is_none_or(|current| current.id != job.id))
            .map(card)
            .collect(),
        finished: jobs
            .iter()
            .filter_map(|job| FinishedDownload::of(job, downloads, &row))
            .collect(),
    }
}

#[cfg(test)]
mod tests;
