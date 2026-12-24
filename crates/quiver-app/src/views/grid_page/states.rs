use gpui::prelude::*;
use gpui::{div, px, App, Div, Entity, FontWeight, SharedString, Window};
use quiver_state::i18n::en::{app, sidebar};
use quiver_state::queries::keys::QueryKey;
use quiver_state::tile::columns_that_fit;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Button, CardGrid, Tile};

use super::content_width;
use crate::model::AppModel;

const NOTICE_AROUND: f32 = 96.0;
const NOTICE_GAP: f32 = 16.0;
const NOTICE_TEXT: f32 = 18.0;
const CAPTION_ABOVE: f32 = 10.0;
const CAPTION_LINE: f32 = 12.0;
const CAPTION_SHARE: f32 = 0.7;

pub fn notice(
    id: impl Into<SharedString>,
    words: String,
    action: Option<Button>,
) -> Div {
    let id: SharedString = id.into();
    let reported = probe(id, Kind::Other, words.clone(), true, "");
    div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(NOTICE_GAP))
        .py(px(NOTICE_AROUND))
        .child(
            div()
                .text_size(px(NOTICE_TEXT))
                .font_weight(FontWeight::SEMIBOLD)
                .child(words),
        )
        .children(action)
        .child(reported)
}

pub fn error_state(
    screen: &str,
    key: QueryKey,
    app: &Entity<AppModel>,
    cx: &App,
) -> Div {
    let queries = app.read(cx).services.queries.clone();
    unreachable_core(screen, app, cx, move || queries.invalidate(&key))
}

pub fn unreachable_core(
    screen: &str,
    app: &Entity<AppModel>,
    cx: &App,
    try_again: impl Fn() + 'static,
) -> Div {
    let model = app.read(cx);
    let (words, retry) = (
        model.t(sidebar::ARROWS_ERROR_TITLE),
        model.t(app::CRASH_RETRY),
    );
    let id = format!("{screen}.error.retry");
    let action = Button::new(SharedString::from(id.clone()))
        .label(retry.clone())
        .child(probe(id, Kind::Button, retry, true, ""))
        .on_click(move |_, _, _| try_again());
    notice(format!("{screen}.error"), words, Some(action))
}

pub fn skeleton(
    screen: &str,
    count: usize,
    columns: usize,
    app: &Entity<AppModel>,
    window: &Window,
    cx: &App,
) -> Div {
    let columns = columns_that_fit(columns, content_width(app.read(cx), window));
    placeholders(screen, count, columns)
}

pub fn placeholders(
    screen: &str,
    count: usize,
    columns: usize,
) -> Div {
    let height = |width| Tile::height(width, false);
    let grid = CardGrid::new(count, columns, height, |_, width, _, cx| {
        let soft = cx.quiver().palette.soft_strong;
        let caption = div()
            .h(px(CAPTION_LINE))
            .w(px(width * CAPTION_SHARE))
            .bg(soft);
        div()
            .child(div().h(px(width / 2.0)).bg(soft))
            .child(caption.mt(px(CAPTION_ABOVE)))
            .into_any_element()
    });
    let id = format!("{screen}.skeleton");
    div()
        .relative()
        .child(grid)
        .child(probe(id, Kind::Other, "", true, ""))
}
