use crate::i18n::message::{Key, Message};

pub const SETTINGS: Key = Key::new("app.settings");
pub const ALREADY_RUNNING: Key = Key::new("app.already_running");
pub const SAVED_SETTINGS_UNREADABLE: Key = Key::new("app.savedSettings.unreadable");
pub const CRASH_TITLE: Key = Key::new("app.crash.title");
pub const CRASH_BODY: Key = Key::new("app.crash.body");
pub const CRASH_RETRY: Key = Key::new("app.crash.retry");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (SETTINGS, Message::Text("Settings")),
    (
        ALREADY_RUNNING,
        Message::Text("Quiver is already running and doesn't answer."),
    ),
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
