use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight};
use quiver_state::dto::config::ConfigDisplayRow;
use quiver_state::i18n::en::search as text;
use quiver_state::i18n::Translator;
use quiver_ui::{ActiveQuiver, CutText};

use crate::views::caption::caption;

const TITLE_BELOW: f32 = 6.0;
const ROW_GAP: f32 = 4.0;
const COLUMN_GAP: f32 = 12.0;
const ASIDE_TEXT: f32 = 12.0;
const SECTION_OF_CORE: &str = "running.search";

pub(super) fn section(
    title: &str,
    aside: Option<String>,
    body: impl IntoElement,
    cx: &App,
) -> Div {
    let quiet = cx.quiver().palette.muted_foreground;
    let aside = aside.map(|aside| {
        div()
            .text_size(px(ASIDE_TEXT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(quiet)
            .child(aside)
    });
    let title = apart()
        .mb(px(TITLE_BELOW))
        .child(caption(title, cx))
        .children(aside);
    div().child(title).child(body)
}

pub(super) fn row(
    label: String,
    value: Div,
    cx: &App,
) -> Div {
    let label = div()
        .flex_none()
        .text_color(cx.quiver().palette.muted_foreground)
        .child(label);
    apart().child(label).child(value.min_w_0())
}

pub(super) fn rows() -> Div {
    div().flex().flex_col().gap(px(ROW_GAP))
}

pub(super) fn apart() -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(COLUMN_GAP))
}

pub(super) fn settings(
    running: Option<&[ConfigDisplayRow]>,
    translator: &Translator,
    cx: &App,
) -> Div {
    let title = translator.t(text::INSPECTOR_SETTINGS);
    let shown = running.unwrap_or_default().iter().map(|setting| {
        row(
            setting.key.clone(),
            div().child(CutText::new(setting.value.clone())),
            cx,
        )
    });
    let body = rows().children(shown);
    section(&title, Some(SECTION_OF_CORE.into()), body, cx)
}
