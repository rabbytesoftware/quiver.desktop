mod build_match;
mod links;
mod maintainers;
mod network;
mod requirements;
mod runs_on;
mod versions;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Div, FontWeight};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::i18n::{Key, Translator};
use quiver_theme::FontFamily;
use quiver_ui::{ActiveQuiver, CutText, Edge, Palette};

use super::ArrowPageView;
use crate::views::caption::caption;

const CARD: &str = "arrow.side-card";
const PADDING_Y: f32 = 4.0;
const SECTION_PADDING_Y: f32 = 16.0;
const SECTION_PADDING_X: f32 = 20.0;
const ROW_HEIGHT: f32 = 28.0;
const ROW_GAP: f32 = 12.0;
const PICKER_ROW_HEIGHT: f32 = 32.0;
const PICKER_ROW_GAP: f32 = 10.0;
const ROW_TEXT: f32 = 13.0;
const VALUE_TEXT: f32 = 12.0;
const LABEL_LINE: f32 = 12.0;
const BELOW_A_LABEL: f32 = 8.0;
const BELOW_A_LABEL_OF_ROWS: f32 = 6.0;

fn labelled(
    label: Key,
    below: f32,
    tr: &Translator,
    cx: &App,
) -> Div {
    let label = caption(&tr.t(label), cx).line(LABEL_LINE);
    div().child(div().mb(px(below)).child(label))
}

fn section(
    label: Key,
    tr: &Translator,
    cx: &App,
) -> Div {
    labelled(label, BELOW_A_LABEL, tr, cx)
}

fn section_of_rows(
    label: Key,
    tr: &Translator,
    cx: &App,
) -> Div {
    labelled(label, BELOW_A_LABEL_OF_ROWS, tr, cx)
}

fn row(
    label: impl IntoElement,
    value: impl IntoElement,
) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(ROW_GAP))
        .min_h(px(ROW_HEIGHT))
        .text_size(px(ROW_TEXT))
        .child(label)
        .child(value)
}

fn picker_row(
    label: impl IntoElement,
    picker: impl IntoElement,
) -> Div {
    row(label, picker)
        .gap(px(PICKER_ROW_GAP))
        .min_h(px(PICKER_ROW_HEIGHT))
}

fn mono(
    words: impl Into<gpui::SharedString>,
    palette: &Palette,
) -> Div {
    div()
        .min_w_0()
        .font_family(FontFamily::Mono.family())
        .text_size(px(VALUE_TEXT))
        .text_color(palette.muted_foreground)
        .child(CutText::new(words))
}

fn named(words: impl Into<gpui::SharedString>) -> Div {
    div()
        .min_w_0()
        .font_family(FontFamily::Mono.family())
        .font_weight(FontWeight::MEDIUM)
        .child(CutText::new(words))
}

pub(super) fn side_card(
    view: &ArrowPageView,
    side: &SideCard,
    cx: &mut Context<ArrowPageView>,
) -> Option<Div> {
    let palette = cx.quiver().palette;
    let tr = view.app.read(cx).translator;
    let sections: Vec<AnyElement> = [
        versions::pickers(view, side, &tr, &palette, cx),
        versions::own(view, side, &tr, &palette, cx),
        build_match::build_match(side, &tr, &palette, cx),
        maintainers::maintainers(side, &tr, cx),
        network::network(side, &tr, &palette, cx),
        requirements::requirements(side, &tr, &palette, cx),
        runs_on::runs_on(side, &tr, &palette, cx),
        links::links(side, &tr, cx),
    ]
    .into_iter()
    .flatten()
    .enumerate()
    .map(|(index, section)| {
        let section = section.px(px(SECTION_PADDING_X)).py(px(SECTION_PADDING_Y));
        match index {
            0 => section.into_any_element(),
            _ => section
                .border_t_1()
                .border_color(palette.line)
                .into_any_element(),
        }
    })
    .collect();
    if sections.is_empty() {
        return None;
    }
    let card = div()
        .debug_selector(|| CARD.into())
        .py(px(PADDING_Y))
        .bg(palette.card)
        .relative()
        .child(Edge::around(palette.line, 0.0))
        .text_color(palette.foreground)
        .children(sections);
    Some(card)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use serde_json::json;

    use super::*;
    use crate::views::arrow_page::testing::page_shown;
    use crate::views::starting::testing::GAME;

    #[gpui::test]
    async fn the_side_card_stands_alone_without_a_readme(cx: &mut TestAppContext) {
        const ABOVE_THE_CARD: f32 = 34.0;
        let mut rig = page_shown(&[(GAME, None)], json!({}), cx).await;
        for (width, is_stacked) in [(1440.0, false), (800.0, true)] {
            rig.in_a_window_of(width);
            let mut bounds = |id| rig.window.debug_bounds(id).unwrap();
            let (hero, card) = (bounds("arrow.hero"), bounds(CARD));
            let row = bounds("arrow.open-settings");
            assert_eq!(card.top() - row.bottom(), px(ABOVE_THE_CARD), "{width}");
            assert_eq!(card.right(), hero.right(), "{width}");
            assert_eq!(card.left() == hero.left(), is_stacked, "{width}");
        }
    }
}
