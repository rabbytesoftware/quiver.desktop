use crate::arrow_details::banner::{Action, ActionRow};
use crate::domain::{ArrowDetail, ArrowState};
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateStatus {
    pub label: Key,
    pub can_update: bool,
}

impl UpdateStatus {
    pub fn of(
        detail: &ArrowDetail,
        row: &ActionRow,
    ) -> Self {
        let is_behind = detail.state == ArrowState::Outdated || detail.available.is_some();
        Self {
            label: match is_behind {
                true => keys::UPDATE_AVAILABLE,
                false => keys::UP_TO_DATE,
            },
            can_update: row.main == Some(Action::Update),
        }
    }
}
