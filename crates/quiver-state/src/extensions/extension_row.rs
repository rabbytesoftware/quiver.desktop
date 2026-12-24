use crate::arrow_details::banner::Action;
use crate::arrow_details::RunState;
use crate::domain::ArrowEntry;

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionRow {
    pub entry: ArrowEntry,
    pub button: Option<Action>,
}

pub(crate) fn button_of(state: RunState) -> Option<Action> {
    match state {
        RunState::Absent | RunState::Removed => Some(Action::Install),
        RunState::Outdated => Some(Action::Update),
        _ => None,
    }
}

impl ExtensionRow {
    pub fn of(entry: ArrowEntry) -> Self {
        Self {
            button: button_of(RunState::from(entry.state)),
            entry,
        }
    }
}
