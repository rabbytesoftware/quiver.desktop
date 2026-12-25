use gpui::prelude::*;
use gpui::{div, px, App, Div};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_state::tile::PlatformMark;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Palette;

use super::{section_of_rows, ROW_TEXT};
use crate::views::tiles::system;

const RUNS_ON: &str = "arrow.runs-on";
const ICON: f32 = 16.0;
const GAP: f32 = 14.0;
const MARK_LINE: f32 = 1.4 * ROW_TEXT;
const ICON_GAP: f32 = 6.0;
const ROW_HEIGHT: f32 = 21.3;

fn drawn(
    mark: &PlatformMark,
    palette: &Palette,
) -> Div {
    let system = system(mark.family);
    let ink = match mark.is_host {
        true => palette.tint,
        false => palette.foreground,
    };
    div()
        .flex()
        .items_center()
        .h(px(MARK_LINE))
        .gap(px(ICON_GAP))
        .text_size(px(ROW_TEXT))
        .text_color(ink)
        .child(system.icon(ICON).color(ink))
        .child(system.name())
}

pub(super) fn runs_on(
    side: &SideCard,
    tr: &Translator,
    palette: &Palette,
    cx: &App,
) -> Option<Div> {
    if side.platforms.is_empty() {
        return None;
    }
    let marks = side.platforms.iter().map(|mark| drawn(mark, palette));
    let names = side.platforms.iter().map(|mark| system(mark.family).name());
    let spoken = names.collect::<Vec<_>>().join(", ");
    let row = div()
        .flex()
        .flex_wrap()
        .min_h(px(ROW_HEIGHT))
        .gap(px(GAP))
        .children(marks);
    let shown = section_of_rows(text::RUNS_ON, tr, cx)
        .debug_selector(|| RUNS_ON.into())
        .relative()
        .child(row)
        .child(probe(
            RUNS_ON,
            Kind::Text,
            tr.t(text::RUNS_ON),
            true,
            spoken,
        ));
    Some(shown)
}
