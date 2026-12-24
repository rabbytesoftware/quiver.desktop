//! Strings of the settings, remote, console and arrow-app screens that the boards added or reworded
//! (the pointer to the Developer tab, the remote subtitle, the hosting pane, the console's controls).

use crate::i18n::message::{Key, Message};

pub const SETTINGS_ABOUT_TITLE: Key = Key::new("screens.settings.about.title");
pub const SETTINGS_ABOUT_APP: Key = Key::new("screens.settings.about.app");
pub const SETTINGS_ABOUT_CORE: Key = Key::new("screens.settings.about.core");
pub const SETTINGS_ABOUT_AHEAD: Key = Key::new("screens.settings.about.ahead");
pub const ARROWAPP_WINDOW_CLOSED: Key = Key::new("screens.arrowApp.windowClosed");
pub const ARROWAPP_OPEN_WINDOW: Key = Key::new("screens.arrowApp.openWindow");
pub const ARROWAPP_EVICTED: Key = Key::new("screens.arrowApp.evicted");
pub const ARROWAPP_FAILED: Key = Key::new("screens.arrowApp.failed");
pub const CONSOLE_CANCEL: Key = Key::new("screens.console.cancel");
pub const CONSOLE_CLEAR: Key = Key::new("screens.console.clear");
pub const CONSOLE_RUNNING: Key = Key::new("screens.console.running");

pub(super) const MESSAGES: &[(Key, Message)] = &[
    (SETTINGS_ABOUT_TITLE, Message::Text("About")),
    (SETTINGS_ABOUT_APP, Message::Text("Quiver Desktop")),
    (SETTINGS_ABOUT_CORE, Message::Text("Quiver Core")),
    (SETTINGS_ABOUT_AHEAD, Message::Text("{version} available")),
    (
        ARROWAPP_WINDOW_CLOSED,
        Message::Text("The page was closed. The app is still running."),
    ),
    (ARROWAPP_OPEN_WINDOW, Message::Text("Open page")),
    (
        ARROWAPP_EVICTED,
        Message::Text("{name} was closed to keep at most {max} apps open."),
    ),
    (
        ARROWAPP_FAILED,
        Message::Text("Couldn’t open the window: {reason}"),
    ),
    (CONSOLE_CANCEL, Message::Text("Cancel")),
    (CONSOLE_CLEAR, Message::Text("Clear")),
    (CONSOLE_RUNNING, Message::Text("Running…")),
];
