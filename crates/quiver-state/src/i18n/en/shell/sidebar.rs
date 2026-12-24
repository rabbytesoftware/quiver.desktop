use crate::i18n::message::{Key, Message};

pub const RESIZE: Key = Key::new("sidebar.resize");
pub const CONSOLE: Key = Key::new("sidebar.console");
pub const ARROWS: Key = Key::new("sidebar.arrows");
pub const ARROWS_LOADING: Key = Key::new("sidebar.arrows.loading");
pub const ARROWS_EMPTY_TITLE: Key = Key::new("sidebar.arrows.empty.title");
pub const ARROWS_EMPTY_BODY: Key = Key::new("sidebar.arrows.empty.body");
pub const ARROWS_ERROR_TITLE: Key = Key::new("sidebar.arrows.error.title");
pub const ARROWS_ERROR_BODY: Key = Key::new("sidebar.arrows.error.body");
pub const UNREACHABLE: Key = Key::new("sidebar.unreachable");
pub const RETRY: Key = Key::new("sidebar.retry");
pub const FOLDER_NAME: Key = Key::new("sidebar.folderName");
pub const FOLD_EXTENSIONS: Key = Key::new("sidebar.foldExtensions");
pub const HOSTS: Key = Key::new("sidebar.hosts");
pub const ADD_HOST: Key = Key::new("sidebar.addHost");
pub const MENU_HIDE: Key = Key::new("sidebar.menu.hide");
pub const HIDE: Key = Key::new("sidebar.hide");
pub const SHOW: Key = Key::new("sidebar.show");
pub const MENU_ON_THE_RIGHT: Key = Key::new("sidebar.menu.onTheRight");
pub const MENU_NEW_FOLDER: Key = Key::new("sidebar.menu.newFolder");
pub const MENU_NEW_FOLDER_MORE: Key = Key::new("sidebar.menu.newFolderMore");
pub const MENU_RENAME: Key = Key::new("sidebar.menu.rename");
pub const MENU_REMOVE_FOLDER: Key = Key::new("sidebar.menu.removeFolder");
pub const MENU_SETTINGS: Key = Key::new("sidebar.menu.settings");
pub const MENU_REMOTE: Key = Key::new("sidebar.menu.remote");
pub const MENU_MANAGE_HOSTS: Key = Key::new("sidebar.menu.manageHosts");
pub const MENU_ADD_HOST: Key = Key::new("sidebar.menu.addHost");
pub const MENU_OPEN_WINDOW: Key = Key::new("sidebar.menu.openWindow");
pub const MENU_MOVE_TO: Key = Key::new("sidebar.menu.moveTo");
pub const MENU_MOVE_NAME_TO: Key = Key::new("sidebar.menu.moveNameTo");
pub const MENU_TOP_LEVEL: Key = Key::new("sidebar.menu.topLevel");
pub const MENU_INSPECT: Key = Key::new("sidebar.menu.inspect");
pub const MENU_UNINSTALL: Key = Key::new("sidebar.menu.uninstall");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (RESIZE, Message::Text("Resize sidebar")),
    (CONSOLE, Message::Text("Daemon console")),
    (ARROWS, Message::Text("Arrows")),
    (ARROWS_LOADING, Message::Text("Loading arrows")),
    (ARROWS_EMPTY_TITLE, Message::Text("No arrows yet")),
    (
        ARROWS_EMPTY_BODY,
        Message::Text("Arrows you install show up here."),
    ),
    (ARROWS_ERROR_TITLE, Message::Text("Can’t reach quiver.core")),
    (
        ARROWS_ERROR_BODY,
        Message::Text(
            "Your arrows are still installed. This list fills in once the connection is back.",
        ),
    ),
    (UNREACHABLE, Message::Text("Can't reach quiver.core.")),
    (RETRY, Message::Text("Retry")),
    (FOLDER_NAME, Message::Text("Folder name")),
    (FOLD_EXTENSIONS, Message::Text("Fold extensions of {name}")),
    (HOSTS, Message::Text("Hosts")),
    (ADD_HOST, Message::Text("Add host")),
    (MENU_HIDE, Message::Text("Hide Sidebar")),
    (HIDE, Message::Text("Hide sidebar")),
    (SHOW, Message::Text("Show sidebar")),
    (MENU_ON_THE_RIGHT, Message::Text("Sidebar on the Right")),
    (MENU_NEW_FOLDER, Message::Text("New folder")),
    (MENU_NEW_FOLDER_MORE, Message::Text("New folder…")),
    (MENU_RENAME, Message::Text("Rename")),
    (MENU_REMOVE_FOLDER, Message::Text("Remove folder")),
    (MENU_SETTINGS, Message::Text("Settings…")),
    (MENU_REMOTE, Message::Text("Remote…")),
    (MENU_MANAGE_HOSTS, Message::Text("Manage hosts…")),
    (MENU_ADD_HOST, Message::Text("Add host…")),
    (MENU_OPEN_WINDOW, Message::Text("Open in its own window")),
    (MENU_MOVE_TO, Message::Text("Move to")),
    (MENU_MOVE_NAME_TO, Message::Text("Move {name} to")),
    (MENU_TOP_LEVEL, Message::Text("Library")),
    (MENU_INSPECT, Message::Text("Inspect…")),
    (MENU_UNINSTALL, Message::Text("Uninstall…")),
];
