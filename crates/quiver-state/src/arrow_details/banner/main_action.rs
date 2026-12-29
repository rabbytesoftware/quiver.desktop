use super::{Action, Situation};
use crate::domain::DownloadJob;

fn usual(situation: Situation) -> Option<Action> {
    match situation {
        Situation::NotInstalled => Some(Action::Install),
        Situation::Uninstalled => Some(Action::Reinstall),
        Situation::Installed => Some(Action::Start),
        Situation::UpdateAvailable | Situation::OpenWithUpdate => Some(Action::Update),
        Situation::Running | Situation::MethodBeside | Situation::NeedsAttention => {
            Some(Action::Stop)
        }
        Situation::Working => None,
    }
}

pub fn main_action(
    situation: Situation,
    job: Option<&DownloadJob>,
) -> Option<Action> {
    let is_away = matches!(situation, Situation::NotInstalled | Situation::Uninstalled);
    match is_away && job.is_some() {
        true => None,
        false => usual(situation),
    }
}
