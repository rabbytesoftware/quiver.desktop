use gpui::prelude::*;
use gpui::{div, px, Context, Div, SharedString};
use quiver_state::i18n::en::search as text;
use quiver_state::search::{SortKey, SORT_KEYS};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, WordButton};

use crate::views::caption::caption;
use crate::views::search::SearchView;

const HEIGHT: f32 = 24.0;
const GAP: f32 = 12.0;
const STATUS_TEXT: f32 = 12.0;
const SOURCES_ABOVE: f32 = 26.0;

pub(in crate::views::search) fn top(
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Div {
    let model = &view.results;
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
        view.sort_by(key, cx);
    });
    WordButton::new(id, view.app.read(cx).t(key.label()), choose).selected(view.sort == key)
}

pub(in crate::views::search) fn sources(
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Option<Div> {
    let app = view.app.read(cx);
    let has_asked = view.session.store.snapshot().job.is_some();
    let words: SharedString = match &view.results.source_line {
        Some(line) => line.text(&app.translator).into(),
        None if has_asked => app.t(text::RESULTS_INSPECT).into(),
        None => return None,
    };
    let open = cx.listener(|view: &mut SearchView, _, _, cx| view.open_inspector(cx));
    let button = WordButton::new("search.sources", words, open).mono();
    Some(div().mt(px(SOURCES_ABOVE)).flex().child(button))
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::search::{SearchPath, SortKey};

    use crate::views::search::tests::show;
    use crate::views::showing::{app_of_the_boards, click};

    #[gpui::test]
    fn a_sort_is_chosen_with_one_press(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx);
        let (view, window) = show(&app, SearchPath::everything("server"), cx);
        for (button, sort) in [
            ("search.sort.stars", SortKey::Stars),
            ("search.sort.name", SortKey::Name),
            ("search.sort.relevance", SortKey::Relevance),
        ] {
            click(window, button);
            assert_eq!(view.read_with(window, |view, _| view.sort), sort);
        }
    }

    #[gpui::test]
    fn the_line_of_the_sources_opens_what_the_search_did(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx);
        let (view, window) = show(&app, SearchPath::everything("rust"), cx);
        click(window, "search.sources");
        assert!(view.read_with(window, |view, _| view.is_inspector_open));
    }

    #[gpui::test]
    fn the_keyboard_goes_back_when_what_the_search_did_is_closed(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx);
        let (view, window) = show(&app, SearchPath::everything("rust"), cx);
        window.update(|window, _| window.focus_next());
        window.run_until_parked();
        let before = window.update(|window, cx| window.focused(cx));
        assert!(before.is_some());
        click(window, "search.sources");
        assert_ne!(window.update(|window, cx| window.focused(cx)), before);
        window.simulate_keystrokes("escape");
        window.run_until_parked();
        assert!(!view.read_with(window, |view, _| view.is_inspector_open));
        assert_eq!(window.update(|window, cx| window.focused(cx)), before);
    }
}
