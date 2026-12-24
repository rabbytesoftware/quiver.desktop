use super::banner_parts::BannerParts;
use super::main_action::main_action;
use super::methods::has_execute;
use super::{Action, JobFailure, ProgressBlock, Situation, StepPreview};
use crate::domain::{is_quiver_own_component, ArrowDetail};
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

fn only_versions(row: ActionRow) -> ActionRow {
    let is_version = |action: &Action| matches!(action, Action::Install | Action::Update);
    let main = row.main.map(|action| match action {
        Action::Reinstall => Action::Install,
        other => other,
    });
    let main = main.filter(is_version);
    ActionRow {
        info: row.info.filter(|_| main.is_some()),
        main,
        block: row.block,
        failure: row.failure,
        ..ActionRow::default()
    }
}

pub fn action_row(
    detail: &ArrowDetail,
    downloads: &HostDownloads,
    platform: &str,
    tr: &Translator,
) -> ActionRow {
    let job = downloads.active_job(&detail.namespace);
    let failed = downloads.failed_job(&detail.namespace);
    let banner = BannerParts {
        detail,
        platform,
        situation: Situation::of(detail, job),
        job,
        has_execute: has_execute(detail, platform),
    };
    let can_run = |action: &Action| *action != Action::Start || banner.has_execute;
    let main = main_action(banner.situation, job.or(failed)).filter(can_run);
    let row = ActionRow {
        info: main
            .as_ref()
            .and_then(|action| StepPreview::of(detail, platform, action, tr)),
        icons: banner.icons(main.as_ref()),
        menu: banner.menu(),
        block: banner.block(downloads, tr),
        failure: failed.map(JobFailure::of),
        main,
    };
    match is_quiver_own_component(&detail.namespace) {
        true => only_versions(row),
        false => row,
    }
}

#[cfg(test)]
#[path = "action_row_tests.rs"]
mod tests;
