use crate::i18n::message::{Key, Message};

pub const DISCOVER: Key = Key::new("nav.discover");
pub const LIBRARY: Key = Key::new("nav.library");
pub const DOWNLOADS: Key = Key::new("nav.downloads");
pub const SETTINGS: Key = Key::new("nav.settings");
pub const BACK: Key = Key::new("nav.back");
pub const LEAVE_HOSTS: Key = Key::new("nav.leaveHosts");
pub const BACK_TO: Key = Key::new("nav.backTo");
pub const FORWARD: Key = Key::new("nav.forward");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (DISCOVER, Message::Text("Discover")),
    (LIBRARY, Message::Text("Library")),
    (DOWNLOADS, Message::Text("Downloads")),
    (SETTINGS, Message::Text("Settings")),
    (BACK, Message::Text("Go back")),
    (LEAVE_HOSTS, Message::Text("Back")),
    (BACK_TO, Message::Text("Back to")),
    (FORWARD, Message::Text("Go forward")),
];
