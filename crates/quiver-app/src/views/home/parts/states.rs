use gpui::prelude::*;
use gpui::{Context, Div};
use quiver_state::i18n::en::home as text;
use quiver_state::queries::keys::home_key;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Button;

use super::titled;
use crate::model::Route;
use crate::views::grid_page::{error_state, notice};
use crate::views::home::{HomeView, SCREEN};

pub(in crate::views::home) fn empty(
    view: &HomeView,
    cx: &Context<HomeView>,
) -> Div {
    let model = view.app.read(cx);
    let (words, search) = (model.t(text::EMPTY_TITLE), model.t(text::EMPTY_CTA));
    let app = view.app.clone();
    let action = Button::new("home.empty.search")
        .label(search.clone())
        .child(probe("home.empty.search", Kind::Button, search, true, ""))
        .on_click(move |_, _, cx| {
            let query = String::new();
            app.update(cx, |model, cx| model.navigate(Route::Search { query }, cx));
        });
    titled(view, cx).child(notice("home.empty", words, Some(action)))
}

pub(in crate::views::home) fn unreachable(
    view: &HomeView,
    cx: &Context<HomeView>,
) -> Div {
    titled(view, cx).child(error_state(SCREEN, home_key(), &view.app, cx))
}
