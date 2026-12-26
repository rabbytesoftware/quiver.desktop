use gpui::prelude::*;
use gpui::{div, px, Context, Div, SharedString};
use quiver_state::i18n::en::search as text;
use quiver_state::search::{SortKey, SORT_KEYS};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, WordButton};

use super::awaited;
use crate::views::caption::caption_in_line;
use crate::views::search::SearchView;

const HEIGHT: f32 = 24.0;
const COUNT_LINE: f32 = 12.0;
const GAP: f32 = 12.0;
const WRAPPED_GAP: f32 = 8.0;
const STATUS_TEXT: f32 = 12.0;
const SOURCES_ABOVE: f32 = 26.0;

pub(in crate::views::search) fn top(
    view: &SearchView,
    cx: &Context<SearchView>,
) -> Div {
    let model = &view.results;
    let app = view.app.read(cx);
    let count = app.translator.t_count(model.count_label, model.count);
    let failure = model.pass_failed.then(|| {
        div()
            .text_size(px(STATUS_TEXT))
            .text_color(cx.quiver().palette.muted_foreground)
            .child(app.t(text::RESULTS_PASS_FAILED))
    });
    let is_unknown = model.is_asking && model.count == 0;
    let shown = match is_unknown {
        true => awaited::count().into_any_element(),
        false => caption_in_line(&count, COUNT_LINE, cx).into_any_element(),
    };
    let said = div()
        .debug_selector(|| "search.count".into())
        .flex()
        .flex_grow()
        .items_center()
        .gap(px(GAP))
        .child(shown)
        .children(failure);
    let sorts = div()
        .flex()
        .flex_none()
        .gap(px(GAP))
        .children(SORT_KEYS.map(|key| sort_button(view, key, cx)));
    div()
        .relative()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap_x(px(GAP))
        .gap_y(px(WRAPPED_GAP))
        .min_h(px(HEIGHT))
        .child(said)
        .child(sorts)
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
    WordButton::new(id, view.app.read(cx).t(key.label()), choose)
        .selected(view.sort == key)
        .disabled(!view.results.sortable)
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
    use gpui::{px, size, TestAppContext};
    use quiver_state::search::{SearchPath, SortKey};

    use crate::views::search::tests::show;
    use crate::views::showing::{app_of_the_boards, click};

    #[gpui::test]
    async fn a_sort_is_chosen_with_one_press(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx).await;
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
    async fn the_sorts_stay_together_at_the_right_of_a_narrow_page_too(cx: &mut TestAppContext) {
        const SORTS: [&str; 3] = [
            "search.sort.relevance",
            "search.sort.name",
            "search.sort.stars",
        ];
        let app = app_of_the_boards(cx).await;
        let (_, window) = show(&app, SearchPath::everything("server"), cx);
        for width in [1440.0, 800.0, 506.0] {
            window.simulate_resize(size(px(width), px(600.0)));
            window.run_until_parked();
            let sorts = SORTS.map(|id| window.debug_bounds(id).expect(id));
            let shelf = window
                .debug_bounds("search.shelf.vault")
                .expect("the shelf");
            assert_eq!(sorts[2].right(), shelf.right(), "{width}");
            for (sort, id) in sorts.iter().zip(SORTS) {
                assert!(sort.right() <= px(width), "{width} {id}");
                assert_eq!(sort.top(), sorts[0].top(), "{width} {id}");
            }
        }
    }

    #[gpui::test]
    async fn sorts_that_wrap_stand_apart_from_the_count(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx).await;
        let (_, window) = show(&app, SearchPath::everything("server"), cx);
        window.simulate_resize(size(px(506.0), px(600.0)));
        window.run_until_parked();
        let [count, sort] =
            ["search.count", "search.sort.stars"].map(|id| window.debug_bounds(id).expect(id));
        assert_eq!(sort.top() - count.bottom(), px(super::WRAPPED_GAP));
    }

    #[gpui::test]
    async fn the_line_of_the_sources_opens_what_the_search_did(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx).await;
        let (view, window) = show(&app, SearchPath::everything("rust"), cx);
        click(window, "search.sources");
        assert!(view.read_with(window, |view, _| view.is_inspector_open));
    }

    #[gpui::test]
    async fn the_keyboard_goes_back_when_what_the_search_did_is_closed(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx).await;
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
