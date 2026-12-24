use crate::i18n::message::{Key, Message};

pub const SAVED: Key = Key::new("arrowSettings.saved");
pub const NOT_SAVED: Key = Key::new("arrowSettings.notSaved");
pub const FROM_NEXT_START: Key = Key::new("arrowSettings.fromNextStart");
pub const OLDER_DATA: Key = Key::new("arrowSettings.olderData");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (SAVED, Message::Text("Saved")),
    (NOT_SAVED, Message::Text("Not saved")),
    (FROM_NEXT_START, Message::Text("Used from the next start")),
    (
        OLDER_DATA,
        Message::Text("Data from the newer version may not open."),
    ),
];
