use super::{
    job_block, run_block, Action, JobFailure, Offer, ProgressBlock, Situation, StepPreview,
};
use crate::domain::ArrowDetail;
use crate::downloads::HostDownloads;
use crate::i18n::Translator;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionRow {
    pub main: Option<Action>,
    pub info: Option<StepPreview>,
    pub icons: Vec<Action>,
    pub menu: Vec<Action>,
    pub block: Option<ProgressBlock>,
    pub failure: Option<JobFailure>,
}

fn shown_block(
    detail: &ArrowDetail,
    downloads: &HostDownloads,
    tr: &Translator,
) -> Option<ProgressBlock> {
    let job = downloads.active_job(&detail.namespace);
    let (state, run) = (detail.state, detail.active_run.as_ref());
    match (Situation::of(detail, job), job) {
        (Situation::MethodBeside, _) => Some(run_block(detail.side_run.as_ref(), state, tr)),
        (_, Some(job)) => Some(job_block(job, downloads, run, tr)),
        (Situation::Working, None) => Some(run_block(run, state, tr)),
        _ => None,
    }
}

pub fn action_row(
    detail: &ArrowDetail,
    downloads: &HostDownloads,
    platform: &str,
    tr: &Translator,
) -> ActionRow {
    let failed = downloads.failed_job(&detail.namespace);
    let Offer { main, icons, menu } = Offer::of(detail, downloads, platform);
    ActionRow {
        info: main
            .as_ref()
            .and_then(|action| StepPreview::of(detail, platform, action)),
        block: shown_block(detail, downloads, tr),
        failure: failed.map(JobFailure::of),
        main,
        icons,
        menu,
    }
}

#[cfg(test)]
#[path = "action_row_tests.rs"]
mod tests;
