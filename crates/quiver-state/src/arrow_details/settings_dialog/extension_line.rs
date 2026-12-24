use super::SettingsInput;
use crate::arrow_details::banner::Action;
use crate::arrow_details::live::with_live;
use crate::arrow_details::page::refusal_of_a_row;
use crate::arrow_details::removal::{offered_removals, Removal};
use crate::arrow_details::status::{compute_status, RunState};
use crate::domain::{ArrowDetail, ArrowEntry};
use crate::extensions::{extensions_of, ExtensionRow};
use crate::i18n::{Key, Translator};

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionLine {
    pub entry: ArrowEntry,
    pub button: Option<Action>,
    pub can_uninstall: bool,
    pub state: Option<Key>,
    pub refusal: Option<String>,
}

fn state_of(entry: &ArrowEntry) -> Option<Key> {
    let state = RunState::from(entry.state);
    let goes_without_saying = matches!(
        state,
        RunState::Ready | RunState::Outdated | RunState::Absent | RunState::Removed
    );
    (!goes_without_saying).then(|| compute_status(state, true, false).label)
}

fn can_uninstall(entry: &ArrowEntry) -> bool {
    let named = ArrowDetail {
        namespace: entry.namespace.clone(),
        ..ArrowDetail::default()
    };
    offered_removals(&with_live(named, Some(entry)), None).contains(&Removal::Uninstall)
}

impl ExtensionLine {
    fn new(
        entry: ArrowEntry,
        input: &SettingsInput<'_>,
        tr: &Translator,
    ) -> Self {
        let failed = input.tries.failed(input.host, &entry.namespace);
        let refusal = refusal_of_a_row(&entry, failed.as_ref(), input.downloads, tr);
        if let Some(job) = input.downloads.card_job(&entry.namespace) {
            return Self {
                entry,
                button: None,
                can_uninstall: false,
                state: Some(job.label()),
                refusal,
            };
        }
        let row = ExtensionRow::of(entry);
        Self {
            can_uninstall: can_uninstall(&row.entry),
            state: state_of(&row.entry),
            entry: row.entry,
            button: row.button,
            refusal,
        }
    }

    pub fn all_of(
        input: &SettingsInput<'_>,
        tr: &Translator,
    ) -> Vec<Self> {
        extensions_of(input.entries, &input.detail.namespace)
            .into_iter()
            .map(|entry| Self::new(entry, input, tr))
            .collect()
    }
}
