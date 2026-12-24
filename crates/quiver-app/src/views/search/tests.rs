use gpui::{size, Entity, TestAppContext, VisualTestContext};
use quiver_state::search::AppInField;

use super::*;
use crate::views::showing::{app_of_the_boards, click, is_shown};

fn show<'a>(
    app: &Entity<AppModel>,
    path: SearchPath,
    cx: &'a mut TestAppContext,
) -> (Entity<SearchView>, &'a mut VisualTestContext) {
    let app = app.clone();
    let (view, window) =
        cx.add_window_view(move |window, cx| SearchView::new(app, path, window, cx));
    window.simulate_resize(size(px(1440.0), px(1400.0)));
    window.run_until_parked();
    (view, window)
}

#[gpui::test]
fn an_answer_is_told_apart_by_what_is_in_the_library(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    let model = view.update(window, |view, cx| view.results(cx));
    assert_eq!((model.vault.len(), model.network.len()), (1, 1));
    let line = model.source_line.expect("the pass has ended");
    assert_eq!((line.sources, line.unavailable), (2, 1));
}

#[gpui::test]
fn a_tag_narrows_the_answer_and_clear_brings_it_back(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (view, window) = show(&app, SearchPath::everything("server"), cx);
    let count =
        |window: &mut VisualTestContext| view.update(window, |view, cx| view.results(cx).count);
    let whole = count(window);
    let host = "search.facet.host.github.com";
    assert!(!is_shown(window, "search.facets.clear"));
    click(window, "search.facet.tag.java");
    assert!(count(window) < whole);
    assert!(is_shown(window, host));
    click(window, "search.facets.clear");
    assert_eq!(count(window), whole);
}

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
fn the_page_of_an_app_has_no_for_and_goes_back_to_the_app(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let parent = AppInField {
        namespace: "github.com/rabbyte/minecraft".into(),
        name: "Minecraft Server".into(),
        icon: None,
        accepts: Vec::new(),
    };
    let path = SearchPath::in_app(parent.clone(), "");
    app.update(cx, |app, cx| {
        app.replace(Route::results(path.clone()), cx);
    });
    let (_, window) = show(&app, path, cx);
    assert!(!is_shown(window, "search.for"));
    click(window, "search.back");
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::arrow(parent.namespace));
}
