use crate::i18n::message::{Key, Message};

pub const SETTINGS: Key = Key::new("app.settings");
pub const SAVED_SETTINGS_UNREADABLE: Key = Key::new("app.savedSettings.unreadable");
pub const CRASH_RETRY: Key = Key::new("app.crash.retry");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (SETTINGS, Message::Text("Settings")),
    (
        SAVED_SETTINGS_UNREADABLE,
        Message::Text("Saved settings couldn't be read"),
    ),
    (CRASH_RETRY, Message::Text("Try again")),
];
