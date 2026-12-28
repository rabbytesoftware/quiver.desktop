use crate::i18n::message::{Key, Message};

pub const GENERAL: Key = Key::new("arrowDialog.general");
pub const VARIABLES: Key = Key::new("arrowDialog.variables");
pub const VERSION: Key = Key::new("arrowDialog.version");
pub const EXTENSIONS: Key = Key::new("arrowDialog.extensions");
pub const DEPENDENCIES: Key = Key::new("arrowDialog.dependencies");
pub const DETAILS: Key = Key::new("arrowDialog.details");
pub const INSTALLED: Key = Key::new("arrowDialog.installed");
pub const LAST_USED: Key = Key::new("arrowDialog.lastUsed");
pub const SIZE: Key = Key::new("arrowDialog.size");
pub const FILES: Key = Key::new("arrowDialog.files");
pub const COMMIT: Key = Key::new("arrowDialog.commit");
pub const MANAGE: Key = Key::new("arrowDialog.manage");
pub const REMOVE_NAMED: Key = Key::new("arrowDialog.removeNamed");
pub const REMOVE: Key = Key::new("arrowDialog.remove");
pub const UNINSTALL_NAMED: Key = Key::new("arrowDialog.uninstallNamed");
pub const UNINSTALL: Key = Key::new("arrowDialog.uninstall");
pub const USED_BY_COUNT: Key = Key::new("arrowDialog.usedByCount");
pub const ALLOWED: Key = Key::new("arrowDialog.allowed");
pub const ASK_AGAIN: Key = Key::new("arrowDialog.askAgain");
pub const UPDATES: Key = Key::new("arrowDialog.updates");
pub const STATUS: Key = Key::new("arrowDialog.status");
pub const UP_TO_DATE: Key = Key::new("arrowDialog.upToDate");
pub const UPDATE_AVAILABLE: Key = Key::new("arrowDialog.updateAvailable");
pub const VERSION_AVAILABLE: Key = Key::new("arrowDialog.versionAvailable");
pub const UPDATE: Key = Key::new("arrowDialog.update");
pub const FOLLOWING: Key = Key::new("arrowDialog.following");
pub const USED_BY: Key = Key::new("arrowDialog.usedBy");
pub const DEPENDS_ON: Key = Key::new("arrowDialog.dependsOn");
pub const TOOL: Key = Key::new("arrowDialog.tool");
pub const SERVICE: Key = Key::new("arrowDialog.service");
pub const REVEAL: Key = Key::new("arrowDialog.reveal");
pub const HIDE: Key = Key::new("arrowDialog.hide");
pub const CLEAR: Key = Key::new("arrowDialog.clear");
pub const CANCEL: Key = Key::new("arrowDialog.cancel");
pub const SAVE: Key = Key::new("arrowDialog.save");
pub const NOT_SAVED: Key = Key::new("arrowDialog.notSaved");
pub const NOT_IN_KEYCHAIN: Key = Key::new("arrowDialog.notInKeychain");
pub const ALLOWED_STAYS: Key = Key::new("arrowDialog.allowedStays");
pub const SWITCH: Key = Key::new("arrowDialog.switch");
pub const SWITCH_NOTE: Key = Key::new("arrowDialog.switchNote");
pub const ROLLING: Key = Key::new("arrowDialog.rolling");
pub const REMOVAL_TITLE: Key = Key::new("arrowDialog.removalTitle");
pub const REMOVAL_EXTENSIONS: Key = Key::new("arrowDialog.removalExtensions");
pub const LEAVING_TITLE: Key = Key::new("arrowDialog.leavingTitle");
pub const LEAVING_DELETES: Key = Key::new("arrowDialog.leavingDeletes");
pub const LEAVING_EXTENSIONS: Key = Key::new("arrowDialog.leavingExtensions");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (GENERAL, Message::Text("General")),
    (VARIABLES, Message::Text("Variables")),
    (VERSION, Message::Text("Version")),
    (EXTENSIONS, Message::Text("Extensions")),
    (DEPENDENCIES, Message::Text("Dependencies")),
    (DETAILS, Message::Text("Details")),
    (INSTALLED, Message::Text("Installed")),
    (LAST_USED, Message::Text("Last used")),
    (SIZE, Message::Text("Size on disk")),
    (FILES, Message::Text("Files")),
    (COMMIT, Message::Text("Commit")),
    (MANAGE, Message::Text("Manage")),
    (
        REMOVE_NAMED,
        Message::Text("Remove {name} from your library"),
    ),
    (REMOVE, Message::Text("Remove")),
    (UNINSTALL_NAMED, Message::Text("Uninstall {name}")),
    (UNINSTALL, Message::Text("Uninstall")),
    (
        USED_BY_COUNT,
        Message::Plural {
            one: "Used by {count} arrow",
            other: "Used by {count} arrows",
        },
    ),
    (
        ALLOWED,
        Message::Text("Allowed to open ports to the internet"),
    ),
    (ASK_AGAIN, Message::Text("Ask again")),
    (UPDATES, Message::Text("Updates")),
    (STATUS, Message::Text("Status")),
    (UP_TO_DATE, Message::Text("Up to date")),
    (UPDATE_AVAILABLE, Message::Text("Update available")),
    (VERSION_AVAILABLE, Message::Text("{version} available")),
    (UPDATE, Message::Text("Update")),
    (FOLLOWING, Message::Text("Following")),
    (USED_BY, Message::Text("Used by")),
    (DEPENDS_ON, Message::Text("Depends on")),
    (TOOL, Message::Text("Tool")),
    (SERVICE, Message::Text("Service")),
    (REVEAL, Message::Text("Reveal")),
    (HIDE, Message::Text("Hide")),
    (CLEAR, Message::Text("Clear")),
    (CANCEL, Message::Text("Cancel")),
    (SAVE, Message::Text("Save")),
    (
        NOT_SAVED,
        Message::Text("Couldn't save {variables} for {name}"),
    ),
    (
        NOT_IN_KEYCHAIN,
        Message::Text("The keychain didn't take it"),
    ),
    (
        ALLOWED_STAYS,
        Message::Text("Couldn't save the settings of {name}"),
    ),
    (SWITCH, Message::Text("Switch")),
    (
        SWITCH_NOTE,
        Message::Text("{from} becomes {to}. Its folder and its data stay."),
    ),
    (ROLLING, Message::Text("{name} (rolling)")),
    (REMOVAL_TITLE, Message::Text("Uninstall {name}?")),
    (LEAVING_TITLE, Message::Text("Remove {name}?")),
    (
        LEAVING_DELETES,
        Message::Text("Its files and saved settings will be deleted."),
    ),
    (
        LEAVING_EXTENSIONS,
        Message::Text("{extensions} will be removed with it."),
    ),
    (
        REMOVAL_EXTENSIONS,
        Message::Text("{extensions} will be uninstalled with it."),
    ),
];
