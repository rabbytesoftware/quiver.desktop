use crate::arrow_details::banner::Action;
use crate::domain::{ArrowEntry, ArrowState};

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionRow {
    pub entry: ArrowEntry,
    pub button: Option<Action>,
}

fn button(state: ArrowState) -> Option<Action> {
    match state {
        ArrowState::Absent | ArrowState::Removed => Some(Action::Install),
        ArrowState::Outdated => Some(Action::Update),
        _ => None,
    }
}

impl ExtensionRow {
    pub fn of(entry: ArrowEntry) -> Self {
        Self {
            button: button(entry.state),
            entry,
        }
    }
}
