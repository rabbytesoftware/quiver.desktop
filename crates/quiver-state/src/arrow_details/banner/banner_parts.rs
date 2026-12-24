use super::custom_method::available_methods;
use super::job_progress::job_block;
use super::progress::run_block;
use super::{Action, ProgressBlock, Situation};
use crate::domain::{ArrowDetail, DownloadJob};
use crate::downloads::HostDownloads;
use crate::i18n::Translator;

pub(super) struct BannerParts<'a> {
    pub(super) detail: &'a ArrowDetail,
    pub(super) platform: &'a str,
    pub(super) situation: Situation,
    pub(super) job: Option<&'a DownloadJob>,
    pub(super) has_execute: bool,
}

impl BannerParts<'_> {
    pub(super) fn icons(
        &self,
        main: Option<&Action>,
    ) -> Vec<Action> {
        let is_installed = matches!(
            self.situation,
            Situation::Installed | Situation::UpdateAvailable
        );
        let can_start = is_installed && self.has_execute && main != Some(&Action::Start);
        let is_at_rest = is_installed || self.situation == Situation::NotInstalled;
        let can_add = is_at_rest && !self.detail.user_installed && self.job.is_none();
        [(can_start, Action::Start), (can_add, Action::AddToLibrary)]
            .into_iter()
            .filter_map(|(is_offered, action)| is_offered.then_some(action))
            .collect()
    }

    pub(super) fn menu(&self) -> Vec<Action> {
        let has_menu = matches!(
            self.situation,
            Situation::Installed | Situation::UpdateAvailable | Situation::Running
        );
        if !has_menu {
            return Vec::new();
        }
        let restarts = self.situation == Situation::Running && self.has_execute;
        let methods = available_methods(self.detail, self.platform)
            .into_iter()
            .map(Action::Run);
        restarts
            .then_some(Action::Restart)
            .into_iter()
            .chain(methods)
            .collect()
    }

    pub(super) fn block(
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
