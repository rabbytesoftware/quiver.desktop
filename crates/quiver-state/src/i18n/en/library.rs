use crate::i18n::message::{Key, Message};

pub const UNREADABLE: Key = Key::new("library.unreadable");
pub const NOT_SAVED: Key = Key::new("library.notSaved");

pub(super) const MESSAGES: &[(Key, Message)] = &[
    (UNREADABLE, Message::Text("Saved library couldn't be read")),
    (NOT_SAVED, Message::Text("Library couldn't be saved")),
];
