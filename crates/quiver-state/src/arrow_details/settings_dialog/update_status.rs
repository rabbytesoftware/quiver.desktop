use crate::arrow_details::banner::{Action, ActionRow};
use crate::domain::ArrowDetail;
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
        Self {
            label: match detail.has_update() {
                true => keys::UPDATE_AVAILABLE,
                false => keys::UP_TO_DATE,
            },
            can_update: row.main == Some(Action::Update),
        }
    }
}
