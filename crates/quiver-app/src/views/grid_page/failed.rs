use gpui::{App, Div, Entity};
use quiver_state::i18n::en::{app, design};
use quiver_state::queries::keys::QueryKey;

use super::notice;
use super::reported_button::reported_button;
use crate::model::AppModel;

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
    let retry = reported_button(
        format!("{screen}.error.retry"),
        model.t(app::CRASH_RETRY),
        move |_| try_again(),
    );
    let words = model.t(design::PAGE_FAILED);
    notice(format!("{screen}.error"), words, Some(retry))
}
