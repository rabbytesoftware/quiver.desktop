use gpui::prelude::*;
use gpui::{div, px, App, Div, Entity, FontWeight, SharedString};
use quiver_state::domain::ConnectionStatus;
use quiver_state::i18n::en::{app, design, remote, sidebar};
use quiver_state::queries::keys::QueryKey;
use quiver_state::settings::SettingsTab;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Button, TrackedText};

use super::notice;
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

pub fn failed_read(
    screen: &str,
    key: QueryKey,
    app: &Entity<AppModel>,
    cx: &App,
) -> Div {
    let queries = app.read(cx).services.queries.clone();
    failed(screen, app, cx, move || queries.invalidate(&key))
}

pub fn failed(
    screen: &str,
    app: &Entity<AppModel>,
    cx: &App,
    try_again: impl Fn() + 'static,
) -> Div {
    let model = app.read(cx);
    let retry = button(
        format!("{screen}.error.retry"),
        model.t(app::CRASH_RETRY),
        move |_| try_again(),
    );
    if model.services.status.status() == ConnectionStatus::Ready {
        let words = model.t(design::PAGE_FAILED);
        return notice(format!("{screen}.error"), words, Some(retry));
    }
    disconnected(screen, retry, app, cx)
}

fn disconnected(
    screen: &str,
    retry: Button,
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
    let opens = app.clone();
    let engine = button(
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

fn button(
    id: String,
    label: String,
    act: impl Fn(&mut App) + 'static,
) -> Button {
    Button::new(SharedString::from(id.clone()))
        .label(label.clone())
        .child(probe(id, Kind::Button, label, true, ""))
        .on_click(move |_, _, cx| act(cx))
}
