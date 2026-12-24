use super::{Action, Situation};
use crate::domain::{DownloadJob, DownloadVerb};
use crate::namespace::selector_of;

fn switch_again(failed: Option<&DownloadJob>) -> Option<Action> {
    let job = failed.filter(|job| job.verb == DownloadVerb::Switch)?;
    let to = selector_of(job.switch_to.as_deref()?).to_string();
    Some(Action::Switch { to })
}

pub fn main_action(
    situation: Situation,
    has_job: bool,
    failed: Option<&DownloadJob>,
    has_execute: bool,
) -> Option<Action> {
    let start = has_execute.then_some(Action::Start);
    match situation {
        Situation::NotInstalled | Situation::Uninstalled if has_job => None,
        Situation::NotInstalled => switch_again(failed).or(Some(Action::Install)),
        Situation::Uninstalled => switch_again(failed).or(Some(Action::Reinstall)),
        Situation::Installed => switch_again(failed).or(start),
        Situation::UpdateAvailable => switch_again(failed).or(Some(Action::Update)),
        Situation::Running | Situation::MethodBeside | Situation::NeedsAttention => {
            Some(Action::Stop)
        }
        Situation::SwitchWaits | Situation::Working => None,
    }
}
