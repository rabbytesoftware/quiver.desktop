use super::{job_block, run_block, Action, Offer, ProgressBlock, Situation, StepPreview};
use crate::arrow_details::unfit::is_unfit_as_read;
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
    pub is_unfit: bool,
}

fn shown_block(
    detail: &ArrowDetail,
    downloads: &HostDownloads,
    name_of: impl Fn(&str) -> String,
    tr: &Translator,
) -> Option<ProgressBlock> {
    let job = downloads.active_job(&detail.namespace);
    let (state, run) = (detail.state, detail.active_run.as_ref());
    match (Situation::of(detail, job), job) {
        (Situation::MethodBeside, _) => Some(run_block(detail.beside_run.as_ref(), state, tr)),
        (_, Some(job)) => Some(job_block(job, downloads, run, name_of, tr)),
        (Situation::Working, None) => Some(run_block(run, state, tr)),
        _ => None,
    }
}

impl ActionRow {
    pub fn is_off(
        &self,
        action: &Action,
    ) -> bool {
        self.is_unfit && action.installs()
    }
}

pub fn action_row(
    detail: &ArrowDetail,
    downloads: &HostDownloads,
    platform: &str,
    name_of: impl Fn(&str) -> String,
    tr: &Translator,
) -> ActionRow {
    let Offer { main, icons, menu } = Offer::of(detail, downloads, platform);
    let would_install = main.as_ref().is_some_and(Action::installs);
    ActionRow {
        is_unfit: would_install && is_unfit_as_read(detail, platform),
        info: main
            .as_ref()
            .and_then(|action| StepPreview::of(detail, platform, action, tr)),
        block: shown_block(detail, downloads, name_of, tr),
        main,
        icons,
        menu,
    }
}

#[cfg(test)]
#[path = "action_row_tests.rs"]
mod tests;
