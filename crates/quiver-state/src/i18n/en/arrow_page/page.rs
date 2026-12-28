use crate::i18n::message::{Key, Message};

pub const PREVIEW: Key = Key::new("arrowPage.preview");
pub const USES: Key = Key::new("arrowPage.uses");
pub const CONFIGURE: Key = Key::new("arrowPage.configure");
pub const MORE: Key = Key::new("arrowPage.more");
pub const EXTENSION_FOR: Key = Key::new("arrowPage.extensionFor");
pub const SETTINGS: Key = Key::new("arrowPage.settings");
pub const INSPECT: Key = Key::new("arrowPage.inspect");
pub const AUTO_MADE: Key = Key::new("arrowPage.autoMade");
pub const AUTO_MADE_BY: Key = Key::new("arrowPage.autoMadeBy");
pub const REQUIREMENTS: Key = Key::new("arrowPage.requirements");
pub const CPU: Key = Key::new("arrowPage.cpu");
pub const MEMORY: Key = Key::new("arrowPage.memory");
pub const DISK: Key = Key::new("arrowPage.disk");
pub const CORES: Key = Key::new("arrowPage.cores");
pub const GIGABYTES: Key = Key::new("arrowPage.gigabytes");
pub const VERSION: Key = Key::new("arrowPage.version");
pub const CHANNEL: Key = Key::new("arrowPage.channel");
pub const APP: Key = Key::new("arrowPage.app");
pub const CORE: Key = Key::new("arrowPage.core");
pub const BUILD_MATCH: Key = Key::new("arrowPage.buildMatch");
pub const HIGH: Key = Key::new("arrowPage.level.high");
pub const MEDIUM: Key = Key::new("arrowPage.level.medium");
pub const LOW: Key = Key::new("arrowPage.level.low");
pub const MAINTAINERS: Key = Key::new("arrowPage.maintainers");
pub const NETWORK: Key = Key::new("arrowPage.network");
pub const RUNS_ON: Key = Key::new("arrowPage.runsOn");
pub const LINKS: Key = Key::new("arrowPage.links");
pub const NOT_FOUND: Key = Key::new("arrowPage.notFound");
pub const NOT_LOADED: Key = Key::new("arrowPage.notLoaded");
pub const GO_TO_DISCOVER: Key = Key::new("arrowPage.goToDiscover");
pub const CLOSE: Key = Key::new("arrowPage.close");
pub const ANYWAY: Key = Key::new("arrowPage.anyway");
pub const BECAUSE: Key = Key::new("arrowPage.because");
pub const RUN_FAILED: Key = Key::new("arrowPage.runFailed");
pub const RUN_FAILED_SHORT: Key = Key::new("arrowPage.runFailedShort");
pub const LOST_TRACK: Key = Key::new("arrowPage.lostTrack");
pub const OTHER_PLATFORM: Key = Key::new("arrowPage.otherPlatform");
pub const UNFIT: Key = Key::new("arrowPage.unfit");
pub const SEARCH_EXTENSIONS: Key = Key::new("arrowPage.searchExtensions");
pub const NO_EXTENSION: Key = Key::new("arrowPage.noExtension");
pub const EVERY_KIND: Key = Key::new("arrowPage.everyKind");
pub const ALL_EXTENSIONS: Key = Key::new("arrowPage.allExtensions");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (PREVIEW, Message::Text("What runs when you choose this")),
    (USES, Message::Text("Uses {variables}")),
    (CONFIGURE, Message::Text("Configure")),
    (MORE, Message::Text("More")),
    (EXTENSION_FOR, Message::Text("Extension for {app}")),
    (SETTINGS, Message::Text("Settings")),
    (INSPECT, Message::Text("Inspect")),
    (AUTO_MADE, Message::Text("Auto-made")),
    (
        AUTO_MADE_BY,
        Message::Text("Auto-made by Quiver from this repository's releases."),
    ),
    (REQUIREMENTS, Message::Text("Requirements")),
    (CPU, Message::Text("CPU")),
    (MEMORY, Message::Text("Memory")),
    (DISK, Message::Text("Disk")),
    (CORES, Message::Text("cores")),
    (GIGABYTES, Message::Text("GB")),
    (VERSION, Message::Text("Version")),
    (CHANNEL, Message::Text("Channel")),
    (APP, Message::Text("App")),
    (CORE, Message::Text("Core")),
    (BUILD_MATCH, Message::Text("Build match")),
    (HIGH, Message::Text("High")),
    (MEDIUM, Message::Text("Medium")),
    (LOW, Message::Text("Low")),
    (MAINTAINERS, Message::Text("Maintainers")),
    (NETWORK, Message::Text("Network")),
    (RUNS_ON, Message::Text("Runs on")),
    (LINKS, Message::Text("Links")),
    (NOT_FOUND, Message::Text("Not found")),
    (NOT_LOADED, Message::Text("Couldn't load this arrow")),
    (GO_TO_DISCOVER, Message::Text("Go to Discover")),
    (CLOSE, Message::Text("Close")),
    (ANYWAY, Message::Text("{action} anyway")),
    (BECAUSE, Message::Text("{line}: {reason}")),
    (RUN_FAILED, Message::Text("The last run of {name} failed")),
    (RUN_FAILED_SHORT, Message::Text("The last run failed")),
    (
        LOST_TRACK,
        Message::Text("Quiver lost track of this process. It may still be running."),
    ),
    (OTHER_PLATFORM, Message::Text("not made for {platform}")),
    (UNFIT, Message::Text("Not made for {platform}")),
    (
        SEARCH_EXTENSIONS,
        Message::Text("Search {app} {extensions}"),
    ),
    (
        NO_EXTENSION,
        Message::Text("Nothing matches that combination."),
    ),
    (EVERY_KIND, Message::Text("All")),
    (ALL_EXTENSIONS, Message::Text("All {count} {extensions}")),
];
