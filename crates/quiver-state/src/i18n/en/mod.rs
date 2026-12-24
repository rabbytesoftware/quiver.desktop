use crate::i18n::message::{Key, Message};

pub mod arrow_page;
pub mod design;
mod discover;
pub mod library;
pub mod locale_meta;
pub mod screens;
mod settings_page;
mod shell;

pub use arrow_page::{arrow, arrowapp, console};
pub use discover::{collections, home, recommended, search};
pub use settings_page::{appearance, mock, remote, settings};
pub use shell::{app, nav, sidebar};

const GROUPS: &[&[(Key, Message)]] = &[
    locale_meta::MESSAGES,
    app::MESSAGES,
    nav::MESSAGES,
    search::MESSAGES,
    sidebar::MESSAGES,
    arrow::MESSAGES,
    arrowapp::MESSAGES,
    settings::MESSAGES,
    appearance::MESSAGES,
    console::MESSAGES,
    design::MESSAGES,
    mock::MESSAGES,
    home::MESSAGES,
    library::MESSAGES,
    recommended::MESSAGES,
    collections::MESSAGES,
    remote::MESSAGES,
    screens::MESSAGES,
    arrow_page::consent::MESSAGES,
    arrow_page::downloads::MESSAGES,
    arrow_page::failed_tries::MESSAGES,
    arrow_page::settings::MESSAGES,
    arrow_page::steps::MESSAGES,
    arrow_page::page::MESSAGES,
    arrow_page::arrow_settings::MESSAGES,
    arrow_page::inspect::MESSAGES,
];

pub(super) fn lookup(key: Key) -> Option<Message> {
    GROUPS
        .iter()
        .flat_map(|group| group.iter())
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, message)| *message)
}

#[cfg(test)]
pub(super) fn all() -> impl Iterator<Item = &'static (Key, Message)> {
    GROUPS.iter().flat_map(|group| group.iter())
}
