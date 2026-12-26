use gpui::prelude::*;
use gpui::{App, Div};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Palette;

use super::{mono, named, row, section_of_rows};

const NETWORK: &str = "arrow.network";

pub(super) fn network(
    side: &SideCard,
    tr: &Translator,
    palette: &Palette,
    cx: &App,
) -> Option<Div> {
    if side.ports.is_empty() {
        return None;
    }
    let rows = side.ports.iter().map(|port| {
        let number = mono(port.number.to_string(), palette);
        row(named(port.name.clone()), number)
    });
    let spoken: Vec<String> = side
        .ports
        .iter()
        .map(|port| format!("{} {}", port.name, port.number))
        .collect();
    let label = tr.t(text::NETWORK);
    let shown = section_of_rows(text::NETWORK, tr, cx)
        .debug_selector(|| NETWORK.into())
        .relative()
        .children(rows)
        .child(probe(NETWORK, Kind::Text, label, true, spoken.join(", ")));
    Some(shown)
}
