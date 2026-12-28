use crate::i18n::message::{Key, Message};

pub const PLACEHOLDER: Key = Key::new("search.placeholder");
pub const LABEL: Key = Key::new("search.label");
pub const RESULTS_COUNT: Key = Key::new("search.results.count");
pub const RESULTS_PASS_FAILED: Key = Key::new("search.results.passFailed");
pub const RESULTS_RETRY: Key = Key::new("search.results.retry");
pub const RESULTS_INSPECT: Key = Key::new("search.results.inspect");
pub const RESULTS_UNREACHABLE: Key = Key::new("search.results.unreachable");
pub const RESULTS_IDLE: Key = Key::new("search.results.idle");
pub const RESULTS_EMPTY_EVERYWHERE: Key = Key::new("search.results.emptyEverywhere");
pub const RESULTS_EMPTY_WITH_REFUSAL: Key = Key::new("search.results.emptyWithRefusal");
pub const SHELF_VAULT: Key = Key::new("search.shelf.vault");
pub const SHELF_NETWORK: Key = Key::new("search.shelf.network");
pub const SORT_RELEVANCE: Key = Key::new("search.sort.relevance");
pub const SORT_NAME: Key = Key::new("search.sort.name");
pub const SORT_STARS: Key = Key::new("search.sort.stars");
pub const NO_APPS: Key = Key::new("search.for.none");
pub const NO_TAGS: Key = Key::new("search.facet.noTags");
pub const NARROW_CLEAR: Key = Key::new("search.narrow.clear");
pub const RESULTS_ONLY_UNFIT: Key = Key::new("search.results.onlyUnfit");
pub const NARROW_EMPTY: Key = Key::new("search.narrow.empty");
pub const INSPECTOR_TITLE: Key = Key::new("search.inspector.title");
pub const INSPECTOR_DESCRIPTION: Key = Key::new("search.inspector.description");
pub const INSPECTOR_PASS: Key = Key::new("search.inspector.pass");
pub const INSPECTOR_QUERY: Key = Key::new("search.inspector.query");
pub const INSPECTOR_JOB: Key = Key::new("search.inspector.job");
pub const INSPECTOR_COUNTS: Key = Key::new("search.inspector.counts");
pub const INSPECTOR_EXPIRES: Key = Key::new("search.inspector.expires");
pub const INSPECTOR_HOSTS: Key = Key::new("search.inspector.hosts");
pub const INSPECTOR_SETTINGS: Key = Key::new("search.inspector.settings");
pub const INSPECTOR_ASKED: Key = Key::new("search.inspector.asked");
pub const INSPECTOR_RUNNING: Key = Key::new("search.inspector.running");
pub const INSPECTOR_CLOSE: Key = Key::new("search.inspector.close");
pub const SHELF_INSTALLED: Key = Key::new("search.shelf.installed");
pub const EXTENSIONS_COUNT: Key = Key::new("search.extensions.count");
pub const FOR_LABEL: Key = Key::new("search.for.label");
pub const FOR_PLACEHOLDER: Key = Key::new("search.for.placeholder");
pub const FOR_PLACEHOLDER_COUNT: Key = Key::new("search.for.placeholderCount");
pub const FACET_TYPE: Key = Key::new("search.facet.type");
pub const FACET_TAGS: Key = Key::new("search.facet.tags");
pub const FACET_SOURCE: Key = Key::new("search.facet.source");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (PLACEHOLDER, Message::Text("Search arrows")),
    (LABEL, Message::Text("Search")),
    (
        RESULTS_COUNT,
        Message::Plural {
            one: "{count} result",
            other: "{count} results",
        },
    ),
    (
        RESULTS_PASS_FAILED,
        Message::Text("The network search did not finish."),
    ),
    (RESULTS_RETRY, Message::Text("Retry in {seconds}s")),
    (RESULTS_INSPECT, Message::Text("Inspect")),
    (RESULTS_UNREACHABLE, Message::Text("Quiver is not running")),
    (RESULTS_IDLE, Message::Text("Type to search.")),
    (
        RESULTS_EMPTY_EVERYWHERE,
        Message::Text("Nothing matched, and every host answered."),
    ),
    (
        RESULTS_EMPTY_WITH_REFUSAL,
        Message::Text("Nothing matched on the hosts that answered."),
    ),
    (
        RESULTS_ONLY_UNFIT,
        Message::Text("Nothing that matched is made for {platform}."),
    ),
    (SHELF_VAULT, Message::Text("In your library")),
    (SHELF_NETWORK, Message::Text("From the network")),
    (SORT_RELEVANCE, Message::Text("Relevance")),
    (SORT_NAME, Message::Text("Name")),
    (SORT_STARS, Message::Text("Stars")),
    (NO_APPS, Message::Text("No apps")),
    (NO_TAGS, Message::Text("No tags")),
    (NARROW_CLEAR, Message::Text("Clear")),
    (
        NARROW_EMPTY,
        Message::Text("Nothing matches that combination."),
    ),
    (INSPECTOR_TITLE, Message::Text("This search")),
    (
        INSPECTOR_DESCRIPTION,
        Message::Text("What the pass did, and what it was allowed to do."),
    ),
    (INSPECTOR_PASS, Message::Text("The pass")),
    (INSPECTOR_QUERY, Message::Text("Query")),
    (INSPECTOR_JOB, Message::Text("Job ID")),
    (
        INSPECTOR_COUNTS,
        Message::Text("Found / verified / skipped"),
    ),
    (INSPECTOR_EXPIRES, Message::Text("Expires at")),
    (INSPECTOR_HOSTS, Message::Text("Hosts")),
    (INSPECTOR_SETTINGS, Message::Text("Settings")),
    (INSPECTOR_ASKED, Message::Text("{count} asked")),
    (
        INSPECTOR_RUNNING,
        Message::Text("The job carries no providers until the pass ends."),
    ),
    (INSPECTOR_CLOSE, Message::Text("Close")),
    (SHELF_INSTALLED, Message::Text("Installed")),
    (
        EXTENSIONS_COUNT,
        Message::Plural {
            one: "{count} extension",
            other: "{count} extensions",
        },
    ),
    (FOR_LABEL, Message::Text("For")),
    (FOR_PLACEHOLDER, Message::Text("Search apps")),
    (
        FOR_PLACEHOLDER_COUNT,
        Message::Plural {
            one: "Search {count} app",
            other: "Search {count} apps",
        },
    ),
    (FACET_TYPE, Message::Text("Type")),
    (FACET_TAGS, Message::Text("Tags")),
    (FACET_SOURCE, Message::Text("Source")),
];
