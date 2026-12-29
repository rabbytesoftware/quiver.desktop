use super::action::EXECUTE;
use crate::domain::{ArrowDetail, ArrowState, DownloadJob};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situation {
    NotInstalled,
    Uninstalled,
    Installed,
    UpdateAvailable,
    Running,
    OpenWithUpdate,
    MethodBeside,
    NeedsAttention,
    Working,
}

fn runs_another_method(detail: &ArrowDetail) -> bool {
    let Some(run) = &detail.active_run else {
        return false;
    };
    let is_up = matches!(detail.state, ArrowState::Running | ArrowState::Detached);
    !(is_up && run.method_name() == EXECUTE)
}

fn at_rest(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Situation {
    match job.is_none() && detail.has_update() {
        true => Situation::UpdateAvailable,
        false => Situation::Installed,
    }
}

fn while_it_runs(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Situation {
    match detail.is_only_open() && job.is_none() && detail.has_update() {
        true => Situation::OpenWithUpdate,
        false => Situation::Running,
    }
}

impl Situation {
    pub fn of(
        detail: &ArrowDetail,
        job: Option<&DownloadJob>,
    ) -> Self {
        if job.is_some_and(|job| job.stage.has_started()) || runs_another_method(detail) {
            return Self::Working;
        }
        match detail.state {
            ArrowState::Absent => Self::NotInstalled,
            ArrowState::Removed => Self::Uninstalled,
            ArrowState::Ready | ArrowState::Outdated => at_rest(detail, job),
            ArrowState::Running if detail.beside_run.is_some() => Self::MethodBeside,
            ArrowState::Running => while_it_runs(detail, job),
            ArrowState::Detached => Self::NeedsAttention,
            ArrowState::Installing
            | ArrowState::Updating
            | ArrowState::Stopping
            | ArrowState::Draining
            | ArrowState::Uninstalling => Self::Working,
        }
    }
}
