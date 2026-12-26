use crate::i18n::message::{Key, Message};

pub const SAVED: Key = Key::new("arrowSettings.saved");
pub const NOT_SAVED: Key = Key::new("arrowSettings.notSaved");
pub const OLDER_DATA: Key = Key::new("arrowSettings.olderData");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (SAVED, Message::Text("Saved")),
    (NOT_SAVED, Message::Text("Not saved")),
    (
        OLDER_DATA,
        Message::Text("Data from the newer version may not open."),
    ),
];
