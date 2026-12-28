use super::{Management, SettingsInput};
use crate::arrow_details::banner::{Action, Offer};
use crate::arrow_details::live::{known_by_row, with_live};
use crate::arrow_details::page::{not_made_for, notice_of_a_row, PageNotice};
use crate::arrow_details::removal::Removal;
use crate::arrow_details::state_label;
use crate::arrow_details::unfit::is_unfit;
use crate::domain::{ArrowDetail, ArrowEntry, ArrowState};
use crate::downloads::named_among;
use crate::extensions::extensions_of;
use crate::i18n::Translator;

const NO_PLATFORM: &str = "";

#[derive(Debug, Clone, PartialEq)]
pub struct ExtensionLine {
    pub entry: ArrowEntry,
    pub button: Option<Action>,
    pub uninstall: Option<Management>,
    pub state: Option<String>,
    pub notice: Option<PageNotice>,
    pub is_unfit: bool,
}

fn state_of(
    entry: &ArrowEntry,
    tr: &Translator,
) -> Option<String> {
    let state = entry.state;
    let goes_without_saying = matches!(
        state,
        ArrowState::Ready | ArrowState::Outdated | ArrowState::Absent | ArrowState::Removed
    );
    (!goes_without_saying).then(|| tr.t(state_label(state)))
}

fn uninstall_of(
    entry: &ArrowEntry,
    input: &SettingsInput<'_>,
) -> Option<Management> {
    if input.removals.contains_key(&entry.namespace) {
        return None;
    }
    let dependents = input.dependents.get(&entry.namespace);
    let named = ArrowDetail {
        namespace: entry.namespace.clone(),
        user_installed: true,
        dependents: dependents.cloned().unwrap_or_default(),
        ..ArrowDetail::default()
    };
    let job = input.downloads.active_job(&entry.namespace);
    let offered = Management::all_of(&with_live(named, Some(entry)), job, input.entries);
    offered
        .into_iter()
        .find(|management| management.removal == Removal::Uninstall)
}

fn as_it_leaves(
    entry: ArrowEntry,
    input: &SettingsInput<'_>,
) -> ArrowEntry {
    match input.removals.get(&entry.namespace) {
        Some(Removal::Uninstall) => ArrowEntry {
            state: ArrowState::Uninstalling,
            ..entry
        },
        _ => entry,
    }
}

impl ExtensionLine {
    fn new(
        entry: ArrowEntry,
        input: &SettingsInput<'_>,
        tr: &Translator,
    ) -> Self {
        let failed = input.tries.failed(input.host, &entry.namespace);
        let notice = notice_of_a_row(&entry, failed.as_ref(), input.downloads, input.entries, tr);
        let name_of = named_among(input.entries);
        if let Some(job) = input.downloads.card_job(&entry.namespace, name_of) {
            return Self {
                entry,
                button: None,
                uninstall: None,
                state: Some(job.text(tr)),
                notice,
                is_unfit: false,
            };
        }
        let offer = Offer::of(&known_by_row(&entry), input.downloads, NO_PLATFORM);
        let button = offer.main.and_then(Action::of_a_version);
        let would_install = button.as_ref().is_some_and(Action::installs);
        let is_unfit = would_install && is_unfit(&entry.compatible_os, input.platform);
        let reason = is_unfit.then(|| not_made_for(input.platform, tr));
        Self {
            button,
            uninstall: uninstall_of(&entry, input),
            state: state_of(&entry, tr),
            entry,
            notice: notice.or(reason),
            is_unfit,
        }
    }

    pub fn all_of(
        input: &SettingsInput<'_>,
        tr: &Translator,
    ) -> Vec<Self> {
        extensions_of(input.entries, &input.detail.namespace)
            .into_iter()
            .map(|entry| Self::new(as_it_leaves(entry, input), input, tr))
            .collect()
    }
}
