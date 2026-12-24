//! English messages for the `home.*` keys. Generated from src/lib/i18n/locales/en.ts, then maintained by hand.

use crate::i18n::message::{Key, Message};

pub const CONTINUE: Key = Key::new("home.continue");
pub const POPULAR_NOW: Key = Key::new("home.popularNow");
pub const YOUR_LIBRARY: Key = Key::new("home.yourLibrary");
pub const ARROWS_COUNT: Key = Key::new("home.arrowsCount");
pub const FOLLOWED_COUNT: Key = Key::new("home.followedCount");
pub const ON_HOST: Key = Key::new("home.onHost");
pub const INSTALLED_COUNT: Key = Key::new("home.installedCount");
pub const LIBRARY: Key = Key::new("home.library");
pub const COLLECTIONS: Key = Key::new("home.collections");
pub const RECOMMENDED: Key = Key::new("home.recommended");
pub const VIEW_ALL_ARROWS: Key = Key::new("home.viewAllArrows");
pub const VIEW_ALL: Key = Key::new("home.viewAll");
pub const EMPTY_TITLE: Key = Key::new("home.empty.title");
pub const EMPTY_DESCRIPTION: Key = Key::new("home.empty.description");
pub const EMPTY_CTA: Key = Key::new("home.empty.cta");
pub const FIRST_LAUNCH_NAME: Key = Key::new("firstLaunch.name");
pub const FIRST_LAUNCH_ABOUT: Key = Key::new("firstLaunch.about");
pub const FIRST_LAUNCH_SLOT: Key = Key::new("firstLaunch.slot");
pub const FIRST_LAUNCH_FETCH: Key = Key::new("firstLaunch.step.fetch");
pub const FIRST_LAUNCH_VERIFY: Key = Key::new("firstLaunch.step.verify");
pub const FIRST_LAUNCH_UNPACK: Key = Key::new("firstLaunch.step.unpack");
pub const FIRST_LAUNCH_REGISTER: Key = Key::new("firstLaunch.step.register");

pub(super) const MESSAGES: &[(Key, Message)] = &[
    (CONTINUE, Message::Text("Continue")),
    (POPULAR_NOW, Message::Text("Popular right now")),
    (YOUR_LIBRARY, Message::Text("Your library")),
    (
        ARROWS_COUNT,
        Message::Plural {
            one: "{count} arrow",
            other: "{count} arrows",
        },
    ),
    (FOLLOWED_COUNT, Message::Text("{count} followed")),
    (ON_HOST, Message::Text("On {host}")),
    (
        INSTALLED_COUNT,
        Message::Plural {
            one: "{count} arrow installed",
            other: "{count} arrows installed",
        },
    ),
    (LIBRARY, Message::Text("Library")),
    (COLLECTIONS, Message::Text("Collections")),
    (RECOMMENDED, Message::Text("Recommended")),
    (
        VIEW_ALL_ARROWS,
        Message::Plural {
            one: "View {count} arrow",
            other: "View all {count} arrows",
        },
    ),
    (VIEW_ALL, Message::Text("View all")),
    (EMPTY_TITLE, Message::Text("Nothing here yet")),
    (
        EMPTY_DESCRIPTION,
        Message::Text("Installed arrows and the collections you follow will show up here."),
    ),
    (EMPTY_CTA, Message::Text("Search for arrows")),
    (FIRST_LAUNCH_NAME, Message::Text("Quiver")),
    (
        FIRST_LAUNCH_ABOUT,
        Message::Text("A truly decentralized, cross-platform, open-source application store."),
    ),
    (FIRST_LAUNCH_SLOT, Message::Text("Your library")),
    (FIRST_LAUNCH_FETCH, Message::Text("Fetch release")),
    (FIRST_LAUNCH_VERIFY, Message::Text("Verify checksum")),
    (FIRST_LAUNCH_UNPACK, Message::Text("Unpack")),
    (FIRST_LAUNCH_REGISTER, Message::Text("Register")),
];
