use gpui::prelude::*;
use gpui::{App, Div};
use quiver_state::arrow_details::page::{Requirement, SideCard};
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Palette;

use super::{mono, row, section_of_rows};

const REQUIREMENTS: &str = "arrow.requirements";

fn amount(
    need: &Requirement,
    tr: &Translator,
) -> String {
    format!("{}{} {}", need.whole, need.fraction, tr.t(need.unit))
}

pub(super) fn requirements(
    side: &SideCard,
    tr: &Translator,
    palette: &Palette,
    cx: &App,
) -> Option<Div> {
    if side.requirements.is_empty() {
        return None;
    }
    let needs = side.requirements.iter();
    let rows = needs
        .clone()
        .map(|need| row(tr.t(need.label), mono(amount(need, tr), palette)));
    let spoken: Vec<String> = needs
        .map(|need| format!("{} {}", tr.t(need.label), amount(need, tr)))
        .collect();
    let label = tr.t(text::REQUIREMENTS);
    let shown = section_of_rows(text::REQUIREMENTS, tr, cx)
        .debug_selector(|| REQUIREMENTS.into())
        .relative()
        .children(rows)
        .child(probe(
            REQUIREMENTS,
            Kind::Text,
            label,
            true,
            spoken.join(", "),
        ));
    Some(shown)
}
