use crate::i18n::message::{Key, Message};

pub const ICON_FALLBACK: Key = Key::new("arrow.icon.fallback");
pub const ERROR: Key = Key::new("arrow.error");
pub const STATE_DISCOVERED: Key = Key::new("arrow.state.discovered");
pub const STATE_ABSENT: Key = Key::new("arrow.state.absent");
pub const STATE_INSTALLING: Key = Key::new("arrow.state.installing");
pub const STATE_READY: Key = Key::new("arrow.state.ready");
pub const STATE_OUTDATED: Key = Key::new("arrow.state.outdated");
pub const STATE_UPDATING: Key = Key::new("arrow.state.updating");
pub const STATE_RUNNING: Key = Key::new("arrow.state.running");
pub const STATE_STOPPING: Key = Key::new("arrow.state.stopping");
pub const STATE_DRAINING: Key = Key::new("arrow.state.draining");
pub const STATE_UNINSTALLING: Key = Key::new("arrow.state.uninstalling");
pub const STATE_REMOVED: Key = Key::new("arrow.state.removed");
pub const ACTION_ADD_TO_LIBRARY: Key = Key::new("arrow.action.addToLibrary");
pub const ACTION_INSTALL: Key = Key::new("arrow.action.install");
pub const ACTION_INSTALLING: Key = Key::new("arrow.action.installing");
pub const ACTION_REMOVE_FROM_LIBRARY: Key = Key::new("arrow.action.removeFromLibrary");
pub const MENU_DETAILS: Key = Key::new("arrow.menu.details");
pub const ACTION_START: Key = Key::new("arrow.action.start");
pub const ACTION_OPEN: Key = Key::new("arrow.action.open");
pub const ACTION_UNINSTALL: Key = Key::new("arrow.action.uninstall");
pub const ACTION_UNINSTALLING: Key = Key::new("arrow.action.uninstalling");
pub const ACTION_UPDATE: Key = Key::new("arrow.action.update");
pub const ACTION_UPDATING: Key = Key::new("arrow.action.updating");
pub const ACTION_STOP: Key = Key::new("arrow.action.stop");
pub const ACTION_STOPPING: Key = Key::new("arrow.action.stopping");
pub const ACTION_DRAINING: Key = Key::new("arrow.action.draining");
pub const ACTION_RESTART: Key = Key::new("arrow.action.restart");
pub const ACTION_REINSTALL: Key = Key::new("arrow.action.reinstall");
pub const UPDATE_RETRY: Key = Key::new("arrow.update.retry");
pub const RELEASE_OFFLINE: Key = Key::new("arrow.release.offline");
pub const RELEASE_RATE_LIMITED: Key = Key::new("arrow.release.rateLimited");
pub const RELEASE_NO_RELEASE: Key = Key::new("arrow.release.noRelease");
pub const RELEASE_NO_ASSET: Key = Key::new("arrow.release.noAsset");
pub const RELEASE_UNSUPPORTED_PLATFORM: Key = Key::new("arrow.release.unsupportedPlatform");
pub const RELEASE_UNVERIFIABLE: Key = Key::new("arrow.release.unverifiable");
pub const RELEASE_UNAVAILABLE: Key = Key::new("arrow.release.unavailable");
pub const RELEASE_NOTHING_AHEAD: Key = Key::new("arrow.release.nothingAhead");
pub const INFERRED_WARNING_ASSUMED_ARCH: Key = Key::new("arrow.inferred.warning.assumed_arch");
pub const INFERRED_WARNING_EMULATED: Key = Key::new("arrow.inferred.warning.emulated");
pub const INFERRED_WARNING_WINDOWS_EXE_UNVERIFIED: Key =
    Key::new("arrow.inferred.warning.windows_exe_unverified");
pub const INFERRED_WARNING_NAME_MISMATCH: Key = Key::new("arrow.inferred.warning.name_mismatch");
pub const INFERRED_WARNING_UNPINNED_ROLLING_TAG: Key =
    Key::new("arrow.inferred.warning.unpinned_rolling_tag");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (ICON_FALLBACK, Message::Text("{name} icon")),
    (ERROR, Message::Text("Couldn't load this arrow.")),
    (STATE_DISCOVERED, Message::Text("Not in library")),
    (STATE_ABSENT, Message::Text("Not installed")),
    (STATE_INSTALLING, Message::Text("Installing…")),
    (STATE_READY, Message::Text("Ready")),
    (STATE_OUTDATED, Message::Text("Update available")),
    (STATE_UPDATING, Message::Text("Updating…")),
    (STATE_RUNNING, Message::Text("Running")),
    (STATE_STOPPING, Message::Text("Stopping…")),
    (STATE_DRAINING, Message::Text("Draining…")),
    (STATE_UNINSTALLING, Message::Text("Uninstalling…")),
    (STATE_REMOVED, Message::Text("Removed")),
    (ACTION_ADD_TO_LIBRARY, Message::Text("Add to Library")),
    (ACTION_INSTALL, Message::Text("Install")),
    (ACTION_INSTALLING, Message::Text("Installing…")),
    (ACTION_REMOVE_FROM_LIBRARY, Message::Text("Remove from Library")),
    (MENU_DETAILS, Message::Text("Open details")),
    (ACTION_START, Message::Text("Start")),
    (ACTION_OPEN, Message::Text("Open")),
    (ACTION_UNINSTALL, Message::Text("Uninstall")),
    (ACTION_UNINSTALLING, Message::Text("Uninstalling…")),
    (ACTION_UPDATE, Message::Text("Update")),
    (ACTION_UPDATING, Message::Text("Updating…")),
    (ACTION_STOP, Message::Text("Stop")),
    (ACTION_STOPPING, Message::Text("Stopping…")),
    (ACTION_DRAINING, Message::Text("Draining…")),
    (ACTION_RESTART, Message::Text("Restart")),
    (ACTION_REINSTALL, Message::Text("Reinstall")),
    (UPDATE_RETRY, Message::Text("Try again")),
    (RELEASE_OFFLINE, Message::Text("Quiver couldn't reach GitHub to find the download. Check your connection and try again.")),
    (RELEASE_RATE_LIMITED, Message::Text("GitHub is temporarily refusing requests from this network. Try again in an hour.")),
    (RELEASE_NO_RELEASE, Message::Text("There is no published Quiver release to download yet.")),
    (RELEASE_NO_ASSET, Message::Text("This Quiver release doesn't include a download for this computer.")),
    (RELEASE_UNSUPPORTED_PLATFORM, Message::Text("Quiver does not publish a download for this kind of computer.")),
    (RELEASE_UNVERIFIABLE, Message::Text("This Quiver release doesn't publish a checksum, so the download can't be verified. Quiver won't replace itself with a file it can't check.")),
    (RELEASE_UNAVAILABLE, Message::Text("Quiver couldn't work out which file to download. Try again later.")),
    (RELEASE_NOTHING_AHEAD, Message::Text("There is nothing newer to update to. The page now shows what Quiver knows.")),
    (INFERRED_WARNING_ASSUMED_ARCH, Message::Text("CPU architecture assumed")),
    (INFERRED_WARNING_EMULATED, Message::Text("Runs through emulation")),
    (INFERRED_WARNING_WINDOWS_EXE_UNVERIFIED, Message::Text("Windows executable not verified")),
    (INFERRED_WARNING_NAME_MISMATCH, Message::Text("Not named after the repository")),
    (INFERRED_WARNING_UNPINNED_ROLLING_TAG, Message::Text("Rolling tag")),
];
