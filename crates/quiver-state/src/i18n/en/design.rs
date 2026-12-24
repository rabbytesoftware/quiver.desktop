use crate::i18n::message::{Key, Message};

pub const STATUS_NEEDS_ATTENTION: Key = Key::new("arrow.status.needsAttention");
pub const TILE_RUNNING: Key = Key::new("tile.badge.running");
pub const TILE_NEEDS_ATTENTION: Key = Key::new("tile.badge.needsAttention");
pub const TILE_UPDATING: Key = Key::new("tile.badge.updating");
pub const TILE_STOPPING: Key = Key::new("tile.badge.stopping");
pub const TILE_UNINSTALLING: Key = Key::new("tile.badge.uninstalling");
pub const TILE_INSTALLING: Key = Key::new("tile.badge.installing");
pub const TILE_WORKING: Key = Key::new("tile.badge.working");
pub const TILE_UPDATE: Key = Key::new("tile.badge.update");
pub const TILE_INSTALLED: Key = Key::new("tile.badge.installed");
pub const TILE_INSTALLED_VERSION: Key = Key::new("tile.heading.installed");
pub const TILE_UPDATE_VERSION: Key = Key::new("tile.heading.update");
pub const TILE_NOT_INSTALLED: Key = Key::new("tile.badge.notInstalled");
pub const VERB_INSTALLING: Key = Key::new("arrow.progress.verb.installing");
pub const VERB_UPDATING: Key = Key::new("arrow.progress.verb.updating");
pub const VERB_UNINSTALLING: Key = Key::new("arrow.progress.verb.uninstalling");
pub const VERB_STOPPING: Key = Key::new("arrow.progress.verb.stopping");
pub const VERB_DRAINING: Key = Key::new("arrow.progress.verb.draining");
pub const VERB_STARTING: Key = Key::new("arrow.progress.verb.starting");
pub const SEARCH_SOURCES: Key = Key::new("search.sources");
pub const SEARCH_UNAVAILABLE: Key = Key::new("search.sourcesUnavailable");
pub const LIBRARY_FILTER_ALL: Key = Key::new("library.filter.all");
pub const LIBRARY_FILTER_RUNNING: Key = Key::new("library.filter.running");
pub const LIBRARY_FILTER_UPDATES: Key = Key::new("library.filter.updates");
pub const POPULAR_TITLE: Key = Key::new("popular.title");
pub const POPULAR_ALL: Key = Key::new("popular.all");
pub const COLLECTION_ARROWS: Key = Key::new("collection.arrowCount");
pub const COLLECTION_UNRESOLVED_TITLE: Key = Key::new("collection.unresolved.title");
pub const COLLECTION_UNRESOLVED_RETRY: Key = Key::new("collection.unresolved.retry");
pub const COLLECTION_UNRESOLVED: Key = Key::new("collection.unresolved.count");
pub const COLLECTION_FOLLOWED: Key = Key::new("collection.followed");
pub const COLLECTION_UNFOLLOWED: Key = Key::new("collection.unfollowed");
pub const COLLECTION_FOLLOW_FAILED: Key = Key::new("collection.follow.failed");
pub const COLLECTION_UNFOLLOW_FAILED: Key = Key::new("collection.unfollow.failed");
pub const COLLECTION_FOLLOWING: Key = Key::new("collection.following");
pub const COLLECTION_FOLLOW: Key = Key::new("collection.follow");
pub const REMOTE_THIS_DEVICE: Key = Key::new("remote.thisDevice");
pub const REMOTE_REMOTE: Key = Key::new("remote.remoteLabel");
pub const REMOTE_NOT_CONNECTED: Key = Key::new("remote.notConnected");
pub const TILE_GET: Key = Key::new("tile.get");
pub const TILE_AUTO_MADE: Key = Key::new("tile.autoMade");
pub const TILE_EXTENSION_FOR: Key = Key::new("tile.extensionFor");
pub const PAGE_FAILED: Key = Key::new("page.failed");
pub const ENGINE_SETTINGS: Key = Key::new("page.engineSettings");

pub(super) const MESSAGES: &[(Key, Message)] = &[
    (STATUS_NEEDS_ATTENTION, Message::Text("Needs attention")),
    (TILE_RUNNING, Message::Text("Running")),
    (TILE_NEEDS_ATTENTION, Message::Text("Needs attention")),
    (TILE_UPDATING, Message::Text("Updating…")),
    (TILE_STOPPING, Message::Text("Stopping…")),
    (TILE_UNINSTALLING, Message::Text("Uninstalling…")),
    (TILE_INSTALLING, Message::Text("Installing…")),
    (TILE_WORKING, Message::Text("Working…")),
    (TILE_UPDATE, Message::Text("Update")),
    (TILE_INSTALLED, Message::Text("Installed")),
    (
        TILE_INSTALLED_VERSION,
        Message::Text("Installed · {version}"),
    ),
    (
        TILE_UPDATE_VERSION,
        Message::Text("Update available · {version}"),
    ),
    (TILE_NOT_INSTALLED, Message::Text("Not installed")),
    (VERB_INSTALLING, Message::Text("Installing")),
    (VERB_UPDATING, Message::Text("Updating")),
    (VERB_UNINSTALLING, Message::Text("Uninstalling")),
    (VERB_STOPPING, Message::Text("Stopping")),
    (VERB_DRAINING, Message::Text("Draining")),
    (VERB_STARTING, Message::Text("Starting")),
    (
        SEARCH_SOURCES,
        Message::Plural {
            one: "Searched {count} source",
            other: "Searched {count} sources",
        },
    ),
    (SEARCH_UNAVAILABLE, Message::Text("{count} unavailable")),
    (LIBRARY_FILTER_ALL, Message::Text("All")),
    (LIBRARY_FILTER_RUNNING, Message::Text("Running")),
    (LIBRARY_FILTER_UPDATES, Message::Text("Updates")),
    (POPULAR_TITLE, Message::Text("Popular")),
    (POPULAR_ALL, Message::Text("All")),
    (
        COLLECTION_ARROWS,
        Message::Plural {
            one: "{count} arrow",
            other: "{count} arrows",
        },
    ),
    (
        COLLECTION_UNRESOLVED_TITLE,
        Message::Text("Couldn't be loaded"),
    ),
    (
        COLLECTION_UNRESOLVED_RETRY,
        Message::Text("Retry to load this arrow."),
    ),
    (COLLECTION_UNRESOLVED, Message::Text("{count} unresolved")),
    (COLLECTION_FOLLOWED, Message::Text("Following {name}")),
    (COLLECTION_UNFOLLOWED, Message::Text("Unfollowed {name}")),
    (
        COLLECTION_FOLLOW_FAILED,
        Message::Text("Couldn't follow {name}"),
    ),
    (
        COLLECTION_UNFOLLOW_FAILED,
        Message::Text("Couldn't unfollow {name}"),
    ),
    (COLLECTION_FOLLOWING, Message::Text("Following")),
    (COLLECTION_FOLLOW, Message::Text("Follow")),
    (REMOTE_THIS_DEVICE, Message::Text("This device")),
    (REMOTE_REMOTE, Message::Text("Remote")),
    (REMOTE_NOT_CONNECTED, Message::Text("Not connected")),
    (TILE_GET, Message::Text("Get")),
    (
        TILE_AUTO_MADE,
        Message::Text("Auto-made by Quiver from this repository’s releases."),
    ),
    (TILE_EXTENSION_FOR, Message::Text("Extension for {name}")),
    (PAGE_FAILED, Message::Text("Couldn’t load this page")),
    (ENGINE_SETTINGS, Message::Text("Check Engine settings")),
];
