use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight};
use quiver_state::arrow_details::page::Requirement;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Palette, TrackedText};

use crate::views::caption::caption;

const REQUIREMENTS: &str = "arrow.requirements";
const HEADING: f32 = 16.0;
const HEADING_LINE: f32 = 1.3 * HEADING;
const HEADING_ABOVE: f32 = 18.0;
const HEADING_BELOW: f32 = 4.0;
const GRID_ABOVE: f32 = 8.0;
const CELL_PADDING_Y: f32 = 16.0;
const CELL_PADDING_X: f32 = 14.0;
const NEXT_CELL_LEFT: f32 = 22.0;
const NUMBER: f32 = 40.0;
const NUMBER_TRACKING: f32 = -0.05 * NUMBER;
const NUMBER_ABOVE: f32 = 10.0;
const UNIT: f32 = 11.0;
const UNIT_GAP: f32 = 6.0;

fn number(
    amount: &str,
    ink: gpui::Hsla,
) -> TrackedText {
    TrackedText::new(amount.to_owned(), NUMBER, NUMBER, NUMBER_TRACKING, ink)
        .family(FontFamily::Display.family())
        .weight(FontWeight::SEMIBOLD)
}

fn cell(
    index: usize,
    need: &Requirement,
    tr: &Translator,
    palette: &Palette,
    cx: &App,
) -> Div {
    let quiet = palette.muted_foreground;
    let unit = TrackedText::new(tr.t(need.unit).to_uppercase(), UNIT, UNIT, 0.0, quiet)
        .family(FontFamily::Mono.family());
    let amount = div()
        .flex()
        .items_baseline()
        .mt(px(NUMBER_ABOVE))
        .child(number(&need.whole, palette.foreground))
        .child(number(&need.fraction, quiet))
        .child(div().ml(px(UNIT_GAP)).child(unit));
    let cell = div()
        .flex_1()
        .min_w_0()
        .py(px(CELL_PADDING_Y))
        .pr(px(CELL_PADDING_X))
        .child(caption(&tr.t(need.label), cx))
        .child(amount);
    match index {
        0 => cell,
        _ => cell
            .pl(px(NEXT_CELL_LEFT))
            .border_l_1()
            .border_color(palette.line),
    }
}

fn spoken(
    needs: &[Requirement],
    tr: &Translator,
) -> String {
    let words = needs.iter().map(|need| {
        let (label, unit) = (tr.t(need.label), tr.t(need.unit));
        format!("{label} {}{} {unit}", need.whole, need.fraction)
    });
    words.collect::<Vec<_>>().join(", ")
}

pub(super) fn requirements(
    needs: &[Requirement],
    tr: &Translator,
    cx: &App,
) -> Option<Div> {
    if needs.is_empty() {
        return None;
    }
    let palette = cx.quiver().palette;
    let title = tr.t(text::REQUIREMENTS);
    let heading = TrackedText::new(
        title.clone(),
        HEADING,
        HEADING_LINE,
        0.0,
        palette.foreground,
    )
    .family(FontFamily::Display.family())
    .weight(FontWeight::SEMIBOLD);
    let cells = needs.iter().enumerate();
    let cells = cells.map(|(index, need)| cell(index, need, tr, &palette, cx));
    let grid = div()
        .flex()
        .mt(px(GRID_ABOVE))
        .border_t_1()
        .border_b_1()
        .border_color(palette.line)
        .children(cells);
    let reported = probe(REQUIREMENTS, Kind::Other, title, true, spoken(needs, tr));
    let shown = div()
        .relative()
        .child(
            div()
                .mt(px(HEADING_ABOVE))
                .mb(px(HEADING_BELOW))
                .child(heading),
        )
        .child(grid)
        .child(reported);
    Some(shown)
}
