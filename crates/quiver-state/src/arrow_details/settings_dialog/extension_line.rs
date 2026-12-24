use crate::arrow_details::banner::Action;
use crate::arrow_details::status::{compute_status, RunState};
use crate::domain::ArrowEntry;
use crate::extensions::{extensions_of, ExtensionRow};
use crate::i18n::Key;

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionLine {
    pub entry: ArrowEntry,
    pub button: Option<Action>,
    pub can_uninstall: bool,
    pub state: Option<Key>,
}

impl ExtensionLine {
    fn new(entry: ArrowEntry) -> Self {
        let state = RunState::from(entry.state);
        let row = ExtensionRow::of(entry);
        Self {
            entry: row.entry,
            button: row.button,
            can_uninstall: matches!(state, RunState::Ready | RunState::Outdated),
            state: (!matches!(
                state,
                RunState::Ready | RunState::Outdated | RunState::Absent | RunState::Removed
            ))
            .then(|| compute_status(state, true, false).label),
        }
    }

    pub fn all_of(
        entries: &[ArrowEntry],
        app: &str,
    ) -> Vec<Self> {
        extensions_of(entries, app)
            .into_iter()
            .map(Self::new)
            .collect()
    }
}
