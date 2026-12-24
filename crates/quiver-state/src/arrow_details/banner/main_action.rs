use super::{Action, Situation};
use crate::domain::{DownloadJob, DownloadStage, DownloadVerb};
use crate::namespace::selector_of;

fn switch_again(job: &DownloadJob) -> Option<Action> {
    let has_failed = job.stage == DownloadStage::Failed && job.verb == DownloadVerb::Switch;
    let to = job.switch_to.as_deref().filter(|_| has_failed)?;
    Some(Action::Switch {
        to: selector_of(to).to_string(),
    })
}

fn usual(situation: Situation) -> Option<Action> {
    match situation {
        Situation::NotInstalled => Some(Action::Install),
        Situation::Uninstalled => Some(Action::Reinstall),
        Situation::Installed => Some(Action::Start),
        Situation::UpdateAvailable => Some(Action::Update),
        Situation::Running | Situation::MethodBeside | Situation::NeedsAttention => {
            Some(Action::Stop)
        }
        Situation::SwitchWaits | Situation::Working => None,
    }
}

pub fn main_action(
    situation: Situation,
    job: Option<&DownloadJob>,
) -> Option<Action> {
    let waits = job.is_some_and(|job| job.stage != DownloadStage::Failed);
    let again = job.and_then(switch_again);
    match situation {
        Situation::NotInstalled | Situation::Uninstalled if waits => None,
        Situation::NotInstalled
        | Situation::Uninstalled
        | Situation::Installed
        | Situation::UpdateAvailable => again.or_else(|| usual(situation)),
        _ => usual(situation),
    }
}
