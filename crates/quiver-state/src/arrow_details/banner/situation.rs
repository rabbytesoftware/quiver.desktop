use super::action::EXECUTE;
use super::job_progress::has_started;
use super::progress::method_of;
use crate::domain::{ArrowDetail, ArrowState, DownloadJob, DownloadVerb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situation {
    NotInstalled,
    Uninstalled,
    Installed,
    UpdateAvailable,
    SwitchWaits,
    Running,
    MethodBeside,
    NeedsAttention,
    Working,
}

fn runs_another_method(detail: &ArrowDetail) -> bool {
    let Some(run) = &detail.active_run else {
        return false;
    };
    let is_up = matches!(detail.state, ArrowState::Running | ArrowState::Detached);
    !(is_up && method_of(run) == EXECUTE)
}

fn at_rest(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Situation {
    if !detail.user_installed {
        return Situation::NotInstalled;
    }
    let has_update = detail.state == ArrowState::Outdated || detail.available.is_some();
    match job.map(|job| job.verb) {
        Some(DownloadVerb::Switch) => Situation::SwitchWaits,
        Some(_) => Situation::Installed,
        None if has_update => Situation::UpdateAvailable,
        None => Situation::Installed,
    }
}

impl Situation {
    pub fn of(
        detail: &ArrowDetail,
        job: Option<&DownloadJob>,
    ) -> Self {
        if job.is_some_and(has_started) || runs_another_method(detail) {
            return Self::Working;
        }
        match detail.state {
            ArrowState::Absent => Self::NotInstalled,
            ArrowState::Removed => Self::Uninstalled,
            ArrowState::Ready | ArrowState::Outdated => at_rest(detail, job),
            ArrowState::Running if detail.side_run.is_some() => Self::MethodBeside,
            ArrowState::Running => Self::Running,
            ArrowState::Detached => Self::NeedsAttention,
            ArrowState::Installing
            | ArrowState::Updating
            | ArrowState::Stopping
            | ArrowState::Draining
            | ArrowState::Uninstalling => Self::Working,
        }
    }
}
