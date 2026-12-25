use crate::i18n::message::{Key, Message};

pub const CONTINUE: Key = Key::new("home.continue");
pub const YOUR_LIBRARY: Key = Key::new("home.yourLibrary");
pub const LIBRARY: Key = Key::new("home.library");
pub const COLLECTIONS: Key = Key::new("home.collections");
pub const VIEW_ALL_ARROWS: Key = Key::new("home.viewAllArrows");
pub const VIEW_ALL: Key = Key::new("home.viewAll");
pub const OPEN_DETAILS: Key = Key::new("home.openDetails");
pub const EMPTY_TITLE: Key = Key::new("home.empty.title");
pub const EMPTY_CTA: Key = Key::new("home.empty.cta");
pub const FIRST_LAUNCH_NAME: Key = Key::new("firstLaunch.name");
pub const FIRST_LAUNCH_ABOUT: Key = Key::new("firstLaunch.about");
pub const FIRST_LAUNCH_VERSION: Key = Key::new("firstLaunch.version");
pub const FIRST_LAUNCH_SLOT: Key = Key::new("firstLaunch.slot");
pub const FIRST_LAUNCH_FETCH: Key = Key::new("firstLaunch.step.fetch");
pub const FIRST_LAUNCH_VERIFY: Key = Key::new("firstLaunch.step.verify");
pub const FIRST_LAUNCH_UNPACK: Key = Key::new("firstLaunch.step.unpack");
pub const FIRST_LAUNCH_REGISTER: Key = Key::new("firstLaunch.step.register");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (CONTINUE, Message::Text("Continue")),
    (YOUR_LIBRARY, Message::Text("Your library")),
    (LIBRARY, Message::Text("Library")),
    (COLLECTIONS, Message::Text("Collections")),
    (
        VIEW_ALL_ARROWS,
        Message::Plural {
            one: "View {count} arrow",
            other: "View all {count} arrows",
        },
    ),
    (VIEW_ALL, Message::Text("View all")),
    (OPEN_DETAILS, Message::Text("Open details")),
    (EMPTY_TITLE, Message::Text("Nothing here yet")),
    (EMPTY_CTA, Message::Text("Search for arrows")),
    (FIRST_LAUNCH_NAME, Message::Text("Quiver")),
    (
        FIRST_LAUNCH_ABOUT,
        Message::Text("A truly decentralized, cross-platform, open-source application store."),
    ),
    (FIRST_LAUNCH_VERSION, Message::Text("latest")),
    (FIRST_LAUNCH_SLOT, Message::Text("Your library")),
    (FIRST_LAUNCH_FETCH, Message::Text("Fetch release")),
    (FIRST_LAUNCH_VERIFY, Message::Text("Verify checksum")),
    (FIRST_LAUNCH_UNPACK, Message::Text("Unpack")),
    (FIRST_LAUNCH_REGISTER, Message::Text("Register")),
];
