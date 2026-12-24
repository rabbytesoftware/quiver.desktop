use crate::i18n::message::{Key, Message};

pub const SETTINGS_ABOUT_TITLE: Key = Key::new("screens.settings.about.title");
pub const SETTINGS_ABOUT_APP: Key = Key::new("screens.settings.about.app");
pub const SETTINGS_ABOUT_CORE: Key = Key::new("screens.settings.about.core");
pub const SETTINGS_ABOUT_AHEAD: Key = Key::new("screens.settings.about.ahead");
pub const CONSOLE_CANCEL: Key = Key::new("screens.console.cancel");
pub const CONSOLE_CLEAR: Key = Key::new("screens.console.clear");
pub const CONSOLE_RUNNING: Key = Key::new("screens.console.running");

pub(super) const MESSAGES: &[(Key, Message)] = &[
    (SETTINGS_ABOUT_TITLE, Message::Text("About")),
    (SETTINGS_ABOUT_APP, Message::Text("Quiver Desktop")),
    (SETTINGS_ABOUT_CORE, Message::Text("Quiver Core")),
    (SETTINGS_ABOUT_AHEAD, Message::Text("{version} available")),
    (CONSOLE_CANCEL, Message::Text("Cancel")),
    (CONSOLE_CLEAR, Message::Text("Clear")),
    (CONSOLE_RUNNING, Message::Text("Running…")),
];
