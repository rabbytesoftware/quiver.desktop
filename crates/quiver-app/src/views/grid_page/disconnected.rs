use gpui::prelude::*;
use gpui::{div, px, App, Div, Entity, FontWeight};
use quiver_state::i18n::en::{app, design, remote, sidebar};
use quiver_state::settings::SettingsTab;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, TrackedText};

use super::back_link;
use super::layout::page_in_place_of;
use super::reported_button::reported_button;
use crate::model::{AppModel, Route};
use crate::views::caption::caption;

const AROUND: f32 = 90.0;
const GAP: f32 = 10.0;
const TITLE: f32 = 44.0;
const TITLE_TRACKING: f32 = -0.04 * TITLE;
const TITLE_WIDTH: f32 = 340.0;
const LABEL_LINE: f32 = 12.0;
const REASON: f32 = 14.0;
const REASON_LINE: f32 = 19.6;
const REASON_ABOVE: f32 = 8.0;
const REASON_WIDTH: f32 = 420.0;
const BUTTONS_ABOVE: f32 = 8.0;

pub fn disconnected(
    app: &Entity<AppModel>,
    cx: &App,
) -> impl IntoElement {
    let route = app.read(cx).route();
    let screen = route.screen();
    let back = route.has_a_way_back().then(|| back_link(screen, app, cx));
    let body = div().children(back).child(why_it_is_empty(screen, app, cx));
    page_in_place_of(screen, app.read(cx), body)
}

fn why_it_is_empty(
    screen: &str,
    app: &Entity<AppModel>,
    cx: &App,
) -> Div {
    let model = app.read(cx);
    let palette = cx.quiver().palette;
    let words = model.t(sidebar::ARROWS_ERROR_TITLE);
    let title = TrackedText::new(
        words.clone(),
        TITLE,
        TITLE,
        TITLE_TRACKING,
        palette.foreground,
    )
    .family(FontFamily::Display.family())
    .weight(FontWeight::SEMIBOLD)
    .wrap();
    let reason = TrackedText::new(
        model.t(design::PAGE_DISCONNECTED),
        REASON,
        REASON_LINE,
        0.0,
        palette.muted_foreground,
    )
    .wrap();
    let asks = app.clone();
    let retry = reported_button(
        format!("{screen}.error.retry"),
        model.t(app::CRASH_RETRY),
        move |cx| asks.update(cx, AppModel::retry_host),
    );
    let opens = app.clone();
    let engine = reported_button(
        format!("{screen}.error.engine"),
        model.t(design::ENGINE_SETTINGS),
        move |cx| {
            let tab = SettingsTab::Engine;
            opens.update(cx, |app, cx| app.navigate(Route::Settings { tab }, cx));
        },
    );
    div()
        .relative()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(GAP))
        .py(px(AROUND))
        .child(
            div()
                .flex()
                .items_center()
                .h(px(LABEL_LINE))
                .w_full()
                .debug_selector(|| "page.disconnected.label".into())
                .child(caption(&model.t(remote::STATUS_DISCONNECTED), cx)),
        )
        .child(
            div()
                .debug_selector(|| "page.disconnected.title".into())
                .max_w(px(TITLE_WIDTH))
                .child(title),
        )
        .child(
            div()
                .mt(px(REASON_ABOVE))
                .debug_selector(|| "page.disconnected.reason".into())
                .max_w(px(REASON_WIDTH))
                .child(reason),
        )
        .child(
            div()
                .flex()
                .gap(px(GAP))
                .mt(px(BUTTONS_ABOVE))
                .child(retry)
                .child(engine),
        )
        .child(probe(
            format!("{screen}.error"),
            Kind::Other,
            words,
            true,
            "",
        ))
}
