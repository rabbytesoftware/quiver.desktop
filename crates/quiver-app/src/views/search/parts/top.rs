use gpui::prelude::*;
use gpui::{div, px, Context, Div, SharedString};
use quiver_state::i18n::en::search as text;
use quiver_state::search::{ResultsModel, SortKey, SORT_KEYS};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, WordButton};

use super::caption::caption;
use crate::views::search::SearchView;

const HEIGHT: f32 = 24.0;
const GAP: f32 = 12.0;
const STATUS_TEXT: f32 = 12.0;
const SOURCES_ABOVE: f32 = 26.0;

pub(in crate::views::search) fn top(
    view: &SearchView,
    model: &ResultsModel,
    cx: &Context<SearchView>,
) -> Div {
    let app = view.app.read(cx);
    let count = app.translator.t_count(model.count_label, model.count);
    let status = match (model.pass_failed, model.searching) {
        (true, _) => Some(app.t(text::RESULTS_PASS_FAILED)),
        (false, true) => Some(app.t(text::RESULTS_SEARCHING)),
        (false, false) => None,
    };
    let status = status.map(|words| {
        div()
            .text_size(px(STATUS_TEXT))
            .text_color(cx.quiver().palette.muted_foreground)
            .child(words)
    });
    let sorts = model
        .sortable
        .then(|| SORT_KEYS.map(|key| sort_button(view, key, cx)));
    div()
        .relative()
        .flex()
        .items_center()
        .gap(px(GAP))
        .min_h(px(HEIGHT))
        .child(div().flex_none().child(caption(&count, cx)))
        .children(status)
        .child(div().flex_1())
        .children(sorts.into_iter().flatten())
        .child(probe("search.count", Kind::Text, count, true, ""))
}

fn sort_button(
    view: &SearchView,
    key: SortKey,
    cx: &Context<SearchView>,
) -> WordButton {
    let id = match key {
        SortKey::Relevance => "search.sort.relevance",
        SortKey::Name => "search.sort.name",
        SortKey::Stars => "search.sort.stars",
    };
    let choose = cx.listener(move |view: &mut SearchView, _, _, cx| {
        view.sort = key;
        cx.notify();
    });
    WordButton::new(id, view.app.read(cx).t(key.label()), choose).selected(view.sort == key)
}

pub(in crate::views::search) fn sources(
    view: &SearchView,
    model: &ResultsModel,
    cx: &Context<SearchView>,
) -> Option<Div> {
    let app = view.app.read(cx);
    let has_asked = view.session.store.snapshot().job.is_some();
    let words: SharedString = match &model.source_line {
        Some(line) => line.text(&app.translator).into(),
        None if has_asked => app.t(text::RESULTS_INSPECT).into(),
        None => return None,
    };
    let open = cx.listener(|view: &mut SearchView, _, _, cx| view.open_inspector(cx));
    let button = WordButton::new("search.sources", words, open).mono();
    Some(div().mt(px(SOURCES_ABOVE)).flex().child(button))
}
