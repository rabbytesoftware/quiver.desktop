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
pub const INSTALL_SHORT: Key = Key::new("tries.failed.short.install");
pub const UPDATE_SHORT: Key = Key::new("tries.failed.short.update");
pub const SWITCH_SHORT: Key = Key::new("tries.failed.short.switch");
pub const STOP_SHORT: Key = Key::new("tries.failed.short.stop");
pub const RUN_SHORT: Key = Key::new("tries.failed.short.run");
pub const UNINSTALL_SHORT: Key = Key::new("tries.failed.short.uninstall");
pub const EXTENSION_STAYS: Key = Key::new("tries.failed.extensionStays");
pub const DEPENDENCY: Key = Key::new("tries.failed.dependency");
pub const LAST_UPDATE_GOES_ON: Key = Key::new("tries.failed.lastUpdateGoesOn");
pub const NOT_ACCEPTED: Key = Key::new("tries.failed.notAccepted");
pub const ANOTHER_HOST: Key = Key::new("tries.failed.anotherHost");
pub const PARENT_MISSING: Key = Key::new("tries.failed.parentMissing");
pub const DID_NOT_STOP: Key = Key::new("tries.failed.didNotStop");
pub const KEYCHAIN_SILENT: Key = Key::new("tries.failed.keychainSilent");
pub const PAIRING_REFUSED: Key = Key::new("tries.failed.pairingRefused");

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
    (INSTALL_SHORT, Message::Text("Couldn't install")),
    (UPDATE_SHORT, Message::Text("Couldn't update")),
    (SWITCH_SHORT, Message::Text("Couldn't switch")),
    (STOP_SHORT, Message::Text("Couldn't stop")),
    (RUN_SHORT, Message::Text("Couldn't run {method}")),
    (UNINSTALL_SHORT, Message::Text("Couldn't uninstall")),
    (
        EXTENSION_STAYS,
        Message::Text("{extensions} couldn't be removed"),
    ),
    (DEPENDENCY, Message::Text("{name} couldn't be installed")),
    (
        LAST_UPDATE_GOES_ON,
        Message::Text("The last update isn't finished yet"),
    ),
    (NOT_ACCEPTED, Message::Text("{parent} doesn't accept it")),
    (ANOTHER_HOST, Message::Text("Another host is in use")),
    (PARENT_MISSING, Message::Text("{parent} isn't installed")),
    (DID_NOT_STOP, Message::Text("It didn't stop")),
    (KEYCHAIN_SILENT, Message::Text("The keychain didn't answer")),
    (
        PAIRING_REFUSED,
        Message::Text("The pairing code wasn't accepted"),
    ),
];
