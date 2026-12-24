use crate::i18n::message::{Key, Message};

pub const SETTINGS: Key = Key::new("app.settings");
pub const CLOSE_TOAST: Key = Key::new("app.toast.close");
pub const SAVED_SETTINGS_UNREADABLE: Key = Key::new("app.savedSettings.unreadable");
pub const CRASH_TITLE: Key = Key::new("app.crash.title");
pub const CRASH_BODY: Key = Key::new("app.crash.body");
pub const CRASH_RETRY: Key = Key::new("app.crash.retry");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (SETTINGS, Message::Text("Settings")),
    (CLOSE_TOAST, Message::Text("Close")),
    (
        SAVED_SETTINGS_UNREADABLE,
        Message::Text("Saved settings couldn't be read"),
    ),
    (CRASH_TITLE, Message::Text("Something went wrong")),
    (
        CRASH_BODY,
        Message::Text("This screen failed to render. The rest of Quiver is unaffected."),
    ),
    (CRASH_RETRY, Message::Text("Try again")),
];
