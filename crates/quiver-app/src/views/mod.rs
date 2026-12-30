#[cfg(test)]
pub(crate) mod alert_in_hand;
pub mod arrow_page;
pub mod banner_controls;
pub mod caption;
pub mod carried_arrow;
pub mod collection;
pub mod collections;
pub mod consent;
pub mod console;
pub mod downloads;
pub mod first_launch;
pub mod grid_page;
pub mod home;
pub mod hosted;
#[cfg(test)]
mod hover_cost;
pub mod library;
#[cfg(test)]
mod list_places;
mod listing;
pub mod measured_banner;
pub mod menus;
#[cfg(test)]
pub mod open_app;
pub mod recommended;
pub mod refused;
pub mod remote;
pub mod removal;
pub mod row_note;
pub mod search;
pub mod settings;
#[cfg(test)]
pub mod showing;
pub mod sidebar;
pub mod starting;
pub mod tiles;

use gpui::{IntoElement, SharedString};
use quiver_ui::inspect::{probe, Kind};

pub fn screen_probe(name: &str) -> impl IntoElement {
    let id: SharedString = format!("screen.{name}").into();
    probe(id, Kind::Screen, name.to_owned(), true, "")
}
