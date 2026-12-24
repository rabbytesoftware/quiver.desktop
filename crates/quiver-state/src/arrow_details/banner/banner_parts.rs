use super::custom_method::custom_methods;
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

    pub(super) fn menu(&self) -> Vec<Action> {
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
