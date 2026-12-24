use super::custom_method::custom_methods;
use super::job_progress::job_block;
use super::main_action::main_action;
use super::methods::has_execute;
use super::progress::run_block;
use super::{Action, JobFailure, ProgressBlock, Situation, StepPreview};
use crate::domain::{is_quiver_own_component, ArrowDetail, DownloadJob};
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

struct Banner<'a> {
    detail: &'a ArrowDetail,
    platform: &'a str,
    situation: Situation,
    job: Option<&'a DownloadJob>,
    has_execute: bool,
}

impl Banner<'_> {
    fn icons(
        &self,
        main: Option<&Action>,
    ) -> Vec<Action> {
        let can_add = !self.detail.user_installed && self.job.is_none();
        match self.situation {
            Situation::NotInstalled if can_add => vec![Action::AddToLibrary],
            Situation::Installed | Situation::UpdateAvailable
                if self.has_execute && main != Some(&Action::Start) =>
            {
                vec![Action::Start]
            }
            _ => Vec::new(),
        }
    }

    fn menu(&self) -> Vec<Action> {
        let has_menu = matches!(
            self.situation,
            Situation::Installed | Situation::UpdateAvailable | Situation::Running
        );
        if !has_menu {
            return Vec::new();
        }
        let restarts = self.situation == Situation::Running && self.has_execute;
        let methods = custom_methods(self.detail, self.platform)
            .into_iter()
            .filter(|method| method.is_available_in(self.detail.state))
            .map(|method| Action::Run(method.name));
        restarts
            .then_some(Action::Restart)
            .into_iter()
            .chain(methods)
            .collect()
    }

    fn block(
        &self,
        downloads: &HostDownloads,
        tr: &Translator,
    ) -> Option<ProgressBlock> {
        let (state, run) = (self.detail.state, self.detail.active_run.as_ref());
        match (self.situation, self.job) {
            (Situation::MethodBeside, _) => {
                Some(run_block(self.detail.side_run.as_ref(), state, tr))
            }
            (_, Some(job)) => Some(job_block(job, downloads, run, tr)),
            (Situation::Working, None) => Some(run_block(run, state, tr)),
            _ => None,
        }
    }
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
    let banner = Banner {
        detail,
        platform,
        situation: Situation::of(detail, job),
        job,
        has_execute: has_execute(detail, platform),
    };
    let main = main_action(banner.situation, job.is_some(), failed, banner.has_execute);
    let row = ActionRow {
        info: main
            .as_ref()
            .and_then(|action| StepPreview::of(detail, platform, action)),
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
