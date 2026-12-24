use crate::i18n::message::{Key, Message};

pub const INSTALL: Key = Key::new("tries.failed.install");
pub const REINSTALL: Key = Key::new("tries.failed.reinstall");
pub const UPDATE: Key = Key::new("tries.failed.update");
pub const SWITCH: Key = Key::new("tries.failed.switch");
pub const START: Key = Key::new("tries.failed.start");
pub const STOP: Key = Key::new("tries.failed.stop");
pub const RESTART: Key = Key::new("tries.failed.restart");
pub const ADD: Key = Key::new("tries.failed.add");
pub const RUN: Key = Key::new("tries.failed.run");
pub const UNINSTALL: Key = Key::new("tries.failed.uninstall");
pub const REMOVE: Key = Key::new("tries.failed.remove");
pub const EXTENSION_STAYS: Key = Key::new("tries.failed.extensionStays");
pub const DEPENDENCY: Key = Key::new("tries.failed.dependency");
pub const ANOTHER_HOST: Key = Key::new("tries.failed.anotherHost");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (INSTALL, Message::Text("Couldn't install {name}")),
    (REINSTALL, Message::Text("Couldn't reinstall {name}")),
    (UPDATE, Message::Text("Couldn't update {name}")),
    (SWITCH, Message::Text("Couldn't switch {name}")),
    (START, Message::Text("Couldn't start {name}")),
    (STOP, Message::Text("Couldn't stop {name}")),
    (RESTART, Message::Text("Couldn't restart {name}")),
    (ADD, Message::Text("Couldn't add {name} to your library")),
    (RUN, Message::Text("Couldn't run {method} on {name}")),
    (UNINSTALL, Message::Text("Couldn't uninstall {name}")),
    (
        REMOVE,
        Message::Text("Couldn't remove {name} from your library"),
    ),
    (
        EXTENSION_STAYS,
        Message::Text("{extensions} couldn't be removed"),
    ),
    (DEPENDENCY, Message::Text("{name} couldn't be installed")),
    (
        ANOTHER_HOST,
        Message::Text("{line}: another host is in use"),
    ),
];
