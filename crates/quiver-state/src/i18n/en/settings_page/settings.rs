use crate::i18n::message::{Key, Message};

pub const TITLE: Key = Key::new("settings.title");
pub const TAB_GENERAL: Key = Key::new("settings.tab.general");
pub const TAB_APPEARANCE: Key = Key::new("settings.tab.appearance");
pub const TAB_ENGINE: Key = Key::new("settings.tab.engine");
pub const TAB_DEVELOPER: Key = Key::new("settings.tab.developer");
pub const TAB_REMOTE: Key = Key::new("settings.tab.remote");
pub const TAB_GENERAL_CONTENTS: Key = Key::new("settings.tab.general.contents");
pub const TAB_APPEARANCE_CONTENTS: Key = Key::new("settings.tab.appearance.contents");
pub const TAB_REMOTE_CONTENTS: Key = Key::new("settings.tab.remote.contents");
pub const TAB_ENGINE_CONTENTS: Key = Key::new("settings.tab.engine.contents");
pub const TAB_DEVELOPER_CONTENTS: Key = Key::new("settings.tab.developer.contents");
pub const GROUP_CLIENT: Key = Key::new("settings.group.client");
pub const GROUP_ENGINE: Key = Key::new("settings.group.engine");
pub const GROUP_DEVELOPER: Key = Key::new("settings.group.developer");
pub const SEARCH_NONE: Key = Key::new("settings.search.none");
pub const ROW_RESET: Key = Key::new("settings.row.reset");
pub const GENERAL_LANGUAGE_TITLE: Key = Key::new("settings.general.language.title");
pub const GENERAL_LANGUAGE_LABEL: Key = Key::new("settings.general.language.label");
pub const GENERAL_LANGUAGE_HINT: Key = Key::new("settings.general.language.hint");
pub const GENERAL_LANGUAGE_SYSTEM: Key = Key::new("settings.general.language.system");
pub const GENERAL_ARROWS_TITLE: Key = Key::new("settings.general.arrows.title");
pub const GENERAL_ARROWS_UNFIT: Key = Key::new("settings.general.arrows.unfit");
pub const GENERAL_BUILD_TITLE: Key = Key::new("settings.general.build.title");
pub const GENERAL_BUILD_INDICATOR: Key = Key::new("settings.general.build.indicator");
pub const GENERAL_BUILD_INDICATOR_DESCRIPTION: Key =
    Key::new("settings.general.build.indicatorDescription");
pub const GENERAL_BUILD_CONSOLE: Key = Key::new("settings.general.build.console");
pub const GENERAL_BUILD_CONSOLE_DESCRIPTION: Key =
    Key::new("settings.general.build.consoleDescription");
pub const GENERAL_BUILD_OPEN_CONSOLE: Key = Key::new("settings.general.build.openConsole");
pub const GENERAL_LIBRARY_TITLE: Key = Key::new("settings.general.library.title");
pub const GENERAL_LIBRARY_LABEL: Key = Key::new("settings.general.library.label");
pub const GENERAL_LIBRARY_DESCRIPTION: Key = Key::new("settings.general.library.description");
pub const DEVELOPER_MOCK_TITLE: Key = Key::new("settings.developer.mock.title");
pub const DEVELOPER_MOCK_SCENARIO: Key = Key::new("settings.developer.mock.scenario");
pub const DEVELOPER_CHAOS_UNREACHABLE: Key = Key::new("settings.developer.chaos.unreachable");
pub const ENGINE_LOADING: Key = Key::new("settings.engine.loading");
pub const ENGINE_RESTART: Key = Key::new("settings.engine.restart");
pub const ENGINE_CORRECTED: Key = Key::new("settings.engine.corrected");
pub const ENGINE_RETRY: Key = Key::new("settings.engine.retry");
pub const ENGINE_CHANNEL_RETRY: Key = Key::new("settings.engine.channelRetry");
pub const ENGINE_PORTS_TITLE: Key = Key::new("settings.engine.ports.title");
pub const ENGINE_PORTS_LOWEST: Key = Key::new("settings.engine.ports.lowest");
pub const ENGINE_PORTS_HIGHEST: Key = Key::new("settings.engine.ports.highest");
pub const ENGINE_PORTS_LOWEST_DESCRIPTION: Key =
    Key::new("settings.engine.ports.lowestDescription");
pub const ENGINE_PORTS_HIGHEST_DESCRIPTION: Key =
    Key::new("settings.engine.ports.highestDescription");
pub const ENGINE_NOTE: Key = Key::new("settings.engine.note");
pub const SEARCH: Key = Key::new("settings.search");
pub const ENGINE_LOGS_TITLE: Key = Key::new("settings.engine.logs.title");
pub const ENGINE_LOGS_DISK: Key = Key::new("settings.engine.logs.disk");
pub const ENGINE_LOGS_DISK_DESCRIPTION: Key = Key::new("settings.engine.logs.diskDescription");
pub const ENGINE_LOGS_LEVEL: Key = Key::new("settings.engine.logs.level");
pub const ENGINE_LOGS_LEVEL_DESCRIPTION: Key = Key::new("settings.engine.logs.levelDescription");
pub const ENGINE_LOGS_LEVEL_DEBUG: Key = Key::new("settings.engine.logs.level.debug");
pub const ENGINE_LOGS_LEVEL_INFO: Key = Key::new("settings.engine.logs.level.info");
pub const ENGINE_LOGS_LEVEL_WARN: Key = Key::new("settings.engine.logs.level.warn");
pub const ENGINE_LOGS_LEVEL_ERROR: Key = Key::new("settings.engine.logs.level.error");
pub const ENGINE_SELF_UPDATE_TITLE: Key = Key::new("settings.engine.selfUpdate.title");
pub const ENGINE_SELF_UPDATE_CHANNEL: Key = Key::new("settings.engine.selfUpdate.channel");
pub const ENGINE_SELF_UPDATE_CHANNEL_DESCRIPTION: Key =
    Key::new("settings.engine.selfUpdate.channelDescription");
pub const ENGINE_SELF_UPDATE_LOADING: Key = Key::new("settings.engine.selfUpdate.loading");
pub const ENGINE_SELF_UPDATE_UNSET: Key = Key::new("settings.engine.selfUpdate.unset");
pub const ENGINE_SELF_UPDATE_INSTALLED: Key = Key::new("settings.engine.selfUpdate.installed");
pub const ENGINE_SELF_UPDATE_AVAILABLE: Key = Key::new("settings.engine.selfUpdate.available");
pub const ENGINE_SELF_UPDATE_CURRENT: Key = Key::new("settings.engine.selfUpdate.current");
pub const ENGINE_SELF_UPDATE_NOTHING_NEW: Key = Key::new("settings.engine.selfUpdate.nothingNew");
pub const ENGINE_SELF_UPDATE_PART_CURRENT: Key = Key::new("settings.engine.selfUpdate.partCurrent");
pub const ENGINE_SELF_UPDATE_UNKNOWN: Key = Key::new("settings.engine.selfUpdate.unknown");
pub const ENGINE_SELF_UPDATE_CHECK: Key = Key::new("settings.engine.selfUpdate.check");
pub const ENGINE_SELF_UPDATE_UNAVAILABLE: Key = Key::new("settings.engine.selfUpdate.unavailable");
pub const ENGINE_AUTO_REGISTER_TITLE: Key = Key::new("settings.engine.autoRegister.title");
pub const ENGINE_AUTO_REGISTER_LABEL: Key = Key::new("settings.engine.autoRegister.label");
pub const ENGINE_AUTO_REGISTER_DESCRIPTION: Key =
    Key::new("settings.engine.autoRegister.description");
pub const ENGINE_AUTO_REGISTER_PENDING: Key = Key::new("settings.engine.autoRegister.pending");
pub const CORE_UPDATES_TITLE: Key = Key::new("settings.core.updates.title");
pub const CORE_VERSION_CHECK_LABEL: Key = Key::new("settings.core.versionCheck.label");
pub const CORE_VERSION_CHECK_DESCRIPTION: Key = Key::new("settings.core.versionCheck.description");
pub const CORE_MANIFESTS_TITLE: Key = Key::new("settings.core.manifests.title");
pub const CORE_FETCH_TIMEOUT_LABEL: Key = Key::new("settings.core.fetchTimeout.label");
pub const CORE_FETCH_TIMEOUT_DESCRIPTION: Key = Key::new("settings.core.fetchTimeout.description");
pub const CORE_SEARCH_TITLE: Key = Key::new("settings.core.search.title");
pub const CORE_PER_SOURCE_LABEL: Key = Key::new("settings.core.perSource.label");
pub const CORE_PER_SOURCE_DESCRIPTION: Key = Key::new("settings.core.perSource.description");
pub const CORE_SOURCE_TIMEOUT_LABEL: Key = Key::new("settings.core.sourceTimeout.label");
pub const CORE_SOURCE_TIMEOUT_DESCRIPTION: Key =
    Key::new("settings.core.sourceTimeout.description");
pub const CORE_MIN_STARS_LABEL: Key = Key::new("settings.core.minStars.label");
pub const CORE_MIN_STARS_DESCRIPTION: Key = Key::new("settings.core.minStars.description");
pub const CORE_RECOMMENDATIONS_TITLE: Key = Key::new("settings.core.recommendations.title");
pub const CORE_RECOMMENDATIONS_LABEL: Key = Key::new("settings.core.recommendations.label");
pub const CORE_RECOMMENDATIONS_DESCRIPTION: Key =
    Key::new("settings.core.recommendations.description");
pub const CORE_REFRESH_LABEL: Key = Key::new("settings.core.refresh.label");
pub const CORE_REFRESH_DESCRIPTION: Key = Key::new("settings.core.refresh.description");
pub const CORE_NETWORK_TITLE: Key = Key::new("settings.core.network.title");
pub const CORE_PORT_FORWARDING_LABEL: Key = Key::new("settings.core.portForwarding.label");
pub const CORE_PORT_FORWARDING_DESCRIPTION: Key =
    Key::new("settings.core.portForwarding.description");
pub const CORE_PENDING_RESTART: Key = Key::new("settings.core.pendingRestart");
pub const ENGINE_PATH_TITLE: Key = Key::new("settings.engine.path.title");
pub const ENGINE_PATH_LABEL: Key = Key::new("settings.engine.path.label");
pub const ENGINE_PATH_LOADING: Key = Key::new("settings.engine.path.loading");
pub const ENGINE_PATH_SETUP: Key = Key::new("settings.engine.path.setup");
pub const ENGINE_PATH_FILES: Key = Key::new("settings.engine.path.files");
pub const ENGINE_PATH_STATE_READY: Key = Key::new("settings.engine.path.state.ready");
pub const ENGINE_PATH_STATE_RESTART: Key = Key::new("settings.engine.path.state.restart");
pub const ENGINE_PATH_DESCRIPTION_SETUP: Key = Key::new("settings.engine.path.description.setup");
pub const ENGINE_PATH_DESCRIPTION_RESTART: Key =
    Key::new("settings.engine.path.description.restart");
pub const ENGINE_PATH_DESCRIPTION_READY: Key = Key::new("settings.engine.path.description.ready");
pub const NOT_CHANGED: Key = Key::new("settings.notChanged");
pub const ENGINE_PATH_NOT_SET_UP: Key = Key::new("settings.engine.path.notSetUp");
pub const ENGINE_SELF_UPDATE_NOT_CHECKED: Key = Key::new("settings.engine.selfUpdate.notChecked");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (TITLE, Message::Text("Settings")),
    (TAB_GENERAL, Message::Text("General")),
    (TAB_APPEARANCE, Message::Text("Appearance")),
    (TAB_ENGINE, Message::Text("Engine")),
    (TAB_DEVELOPER, Message::Text("Developer")),
    (TAB_REMOTE, Message::Text("Remote control")),
    (
        TAB_GENERAL_CONTENTS,
        Message::Text("language arrows host about updates version"),
    ),
    (
        TAB_APPEARANCE_CONTENTS,
        Message::Text(
            "theme color light dark auto presets strength texture gradient sidebar side layout",
        ),
    ),
    (
        TAB_REMOTE_CONTENTS,
        Message::Text("hosts remote add pair device"),
    ),
    (
        TAB_ENGINE_CONTENTS,
        Message::Text("ports logs updates core version"),
    ),
    (
        TAB_DEVELOPER_CONTENTS,
        Message::Text("builds console library own components"),
    ),
    (GROUP_CLIENT, Message::Text("Client")),
    (GROUP_ENGINE, Message::Text("Engine")),
    (GROUP_DEVELOPER, Message::Text("Developer")),
    (SEARCH_NONE, Message::Text("No settings match")),
    (ROW_RESET, Message::Text("Reset {setting}")),
    (GENERAL_LANGUAGE_TITLE, Message::Text("Language")),
    (GENERAL_LANGUAGE_LABEL, Message::Text("Display language")),
    (
        GENERAL_LANGUAGE_HINT,
        Message::Text("Language for Quiver's interface"),
    ),
    (
        GENERAL_LANGUAGE_SYSTEM,
        Message::Text("System ({language})"),
    ),
    (GENERAL_BUILD_TITLE, Message::Text("Builds")),
    (GENERAL_BUILD_INDICATOR, Message::Text("Build indicator")),
    (
        GENERAL_BUILD_INDICATOR_DESCRIPTION,
        Message::Text("Show the core and app builds in the sidebar footer."),
    ),
    (GENERAL_BUILD_CONSOLE, Message::Text("Daemon console")),
    (
        GENERAL_BUILD_CONSOLE_DESCRIPTION,
        Message::Text("Logs and commands from quiver.core"),
    ),
    (GENERAL_BUILD_OPEN_CONSOLE, Message::Text("Open console")),
    (GENERAL_ARROWS_TITLE, Message::Text("Arrows")),
    (
        GENERAL_ARROWS_UNFIT,
        Message::Text("List arrows not made for the current host"),
    ),
    (GENERAL_LIBRARY_TITLE, Message::Text("Library")),
    (
        GENERAL_LIBRARY_LABEL,
        Message::Text("Show Quiver's own components"),
    ),
    (
        GENERAL_LIBRARY_DESCRIPTION,
        Message::Text("Quiver Core and Quiver Desktop"),
    ),
    (DEVELOPER_MOCK_TITLE, Message::Text("Mock server")),
    (DEVELOPER_MOCK_SCENARIO, Message::Text("Scenario")),
    (
        DEVELOPER_CHAOS_UNREACHABLE,
        Message::Text("Daemon unreachable"),
    ),
    (ENGINE_LOADING, Message::Text("Loading engine settings")),
    (
        ENGINE_RESTART,
        Message::Text("These settings take effect the next time quiver.core restarts."),
    ),
    (
        ENGINE_CORRECTED,
        Message::Text(
            "The daemon could not use these settings and fell back to their defaults: {settings}.",
        ),
    ),
    (ENGINE_RETRY, Message::Text("Try again")),
    (ENGINE_CHANNEL_RETRY, Message::Text("Retry")),
    (ENGINE_PORTS_TITLE, Message::Text("Ports")),
    (ENGINE_PORTS_LOWEST, Message::Text("Lowest port")),
    (ENGINE_PORTS_HIGHEST, Message::Text("Highest port")),
    (
        ENGINE_PORTS_LOWEST_DESCRIPTION,
        Message::Text("First port arrows may use"),
    ),
    (
        ENGINE_PORTS_HIGHEST_DESCRIPTION,
        Message::Text("Last port arrows may use"),
    ),
    (
        ENGINE_NOTE,
        Message::Text("Settings for the quiver.core running on {host}."),
    ),
    (SEARCH, Message::Text("Search settings")),
    (ENGINE_LOGS_TITLE, Message::Text("Logs")),
    (ENGINE_LOGS_DISK, Message::Text("Write logs to disk")),
    (
        ENGINE_LOGS_DISK_DESCRIPTION,
        Message::Text("Keep the daemon's log between restarts"),
    ),
    (ENGINE_LOGS_LEVEL, Message::Text("Level")),
    (
        ENGINE_LOGS_LEVEL_DESCRIPTION,
        Message::Text("How much detail the daemon writes"),
    ),
    (ENGINE_LOGS_LEVEL_DEBUG, Message::Text("Debug")),
    (ENGINE_LOGS_LEVEL_INFO, Message::Text("Info")),
    (ENGINE_LOGS_LEVEL_WARN, Message::Text("Warn")),
    (ENGINE_LOGS_LEVEL_ERROR, Message::Text("Error")),
    (ENGINE_SELF_UPDATE_TITLE, Message::Text("Updates")),
    (ENGINE_SELF_UPDATE_CHANNEL, Message::Text("Update channel")),
    (
        ENGINE_SELF_UPDATE_CHANNEL_DESCRIPTION,
        Message::Text("Release channel for quiver.core's own updates"),
    ),
    (
        ENGINE_SELF_UPDATE_LOADING,
        Message::Text("Loading channels…"),
    ),
    (ENGINE_SELF_UPDATE_UNSET, Message::Text("Not set")),
    (
        ENGINE_SELF_UPDATE_INSTALLED,
        Message::Text("Installed version"),
    ),
    (
        ENGINE_SELF_UPDATE_AVAILABLE,
        Message::Text("Available version"),
    ),
    (ENGINE_SELF_UPDATE_CURRENT, Message::Text("Up to date")),
    (
        ENGINE_SELF_UPDATE_NOTHING_NEW,
        Message::Text("Quiver is up to date"),
    ),
    (
        ENGINE_SELF_UPDATE_PART_CURRENT,
        Message::Text("{part} is up to date"),
    ),
    (ENGINE_SELF_UPDATE_UNKNOWN, Message::Text("Unknown")),
    (ENGINE_SELF_UPDATE_CHECK, Message::Text("Check for updates")),
    (
        ENGINE_SELF_UPDATE_UNAVAILABLE,
        Message::Text("Couldn't load quiver.core's channels"),
    ),
    (ENGINE_AUTO_REGISTER_TITLE, Message::Text("Arrows")),
    (
        ENGINE_AUTO_REGISTER_LABEL,
        Message::Text("Auto-register arrows from repositories without an ARROW.md"),
    ),
    (
        ENGINE_AUTO_REGISTER_DESCRIPTION,
        Message::Text("Built from their release downloads"),
    ),
    (
        ENGINE_AUTO_REGISTER_PENDING,
        Message::Text("Restart quiver.core to apply this change."),
    ),
    (CORE_UPDATES_TITLE, Message::Text("Updates")),
    (
        CORE_VERSION_CHECK_LABEL,
        Message::Text("Check installed arrows for updates every"),
    ),
    (
        CORE_VERSION_CHECK_DESCRIPTION,
        Message::Text("0s turns it off"),
    ),
    (CORE_MANIFESTS_TITLE, Message::Text("Manifests")),
    (CORE_FETCH_TIMEOUT_LABEL, Message::Text("Download timeout")),
    (
        CORE_FETCH_TIMEOUT_DESCRIPTION,
        Message::Text("For an ARROW.md or a release file"),
    ),
    (CORE_SEARCH_TITLE, Message::Text("Search")),
    (CORE_PER_SOURCE_LABEL, Message::Text("Results per source")),
    (
        CORE_PER_SOURCE_DESCRIPTION,
        Message::Text("For each search"),
    ),
    (CORE_SOURCE_TIMEOUT_LABEL, Message::Text("Source timeout")),
    (
        CORE_SOURCE_TIMEOUT_DESCRIPTION,
        Message::Text("For each search"),
    ),
    (
        CORE_MIN_STARS_LABEL,
        Message::Text("Stars needed without a manifest"),
    ),
    (
        CORE_MIN_STARS_DESCRIPTION,
        Message::Text("For repositories with no ARROW.md in search"),
    ),
    (CORE_RECOMMENDATIONS_TITLE, Message::Text("Recommendations")),
    (
        CORE_RECOMMENDATIONS_LABEL,
        Message::Text("Recommend arrows on Discover"),
    ),
    (
        CORE_RECOMMENDATIONS_DESCRIPTION,
        Message::Text("Shelves read from the network"),
    ),
    (
        CORE_REFRESH_LABEL,
        Message::Text("Refresh recommendations every"),
    ),
    (
        CORE_REFRESH_DESCRIPTION,
        Message::Text("Shelves read from the network"),
    ),
    (CORE_NETWORK_TITLE, Message::Text("Network")),
    (
        CORE_PORT_FORWARDING_LABEL,
        Message::Text("Open ports on the router"),
    ),
    (
        CORE_PORT_FORWARDING_DESCRIPTION,
        Message::Text("UPnP or NAT-PMP, for the ports arrows serve on"),
    ),
    (
        CORE_PENDING_RESTART,
        Message::Text("Saved. Restart quiver.core to apply it."),
    ),
    (ENGINE_PATH_TITLE, Message::Text("Command line")),
    (
        ENGINE_PATH_LABEL,
        Message::Text("Use Quiver commands in a terminal"),
    ),
    (ENGINE_PATH_LOADING, Message::Text("Checking your PATH…")),
    (ENGINE_PATH_SETUP, Message::Text("Set up PATH")),
    (ENGINE_PATH_FILES, Message::Text("Configuration: {files}.")),
    (ENGINE_PATH_STATE_READY, Message::Text("Ready")),
    (ENGINE_PATH_STATE_RESTART, Message::Text("Configured")),
    (
        ENGINE_PATH_DESCRIPTION_SETUP,
        Message::Text("Adds {dir} to your PATH"),
    ),
    (
        ENGINE_PATH_DESCRIPTION_RESTART,
        Message::Text("On your PATH in new terminals"),
    ),
    (ENGINE_PATH_DESCRIPTION_READY, Message::Text("On your PATH")),
    (NOT_CHANGED, Message::Text("Couldn't save the settings")),
    (
        ENGINE_PATH_NOT_SET_UP,
        Message::Text("Couldn't set up PATH"),
    ),
    (
        ENGINE_SELF_UPDATE_NOT_CHECKED,
        Message::Text("Couldn't check for updates"),
    ),
];
