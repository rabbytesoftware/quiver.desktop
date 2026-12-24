use gpui::{size, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use quiver_state::core_api::Method;
use quiver_state::search::AppInField;
use serde_json::json;

use super::*;
use crate::views::showing::{app_of_the_boards, click, is_shown};
use crate::views::starting::testing::{core_app, wait_for};

fn show<'a>(
    app: &Entity<AppModel>,
    path: SearchPath,
    cx: &'a mut TestAppContext,
) -> (Entity<SearchView>, &'a mut VisualTestContext) {
    let app = app.clone();
    let (root, window) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|cx| SearchView::new(app, path, window, cx));
        Root::new(view, window, cx)
    });
    let view = root.read_with(window, |root, _| root.view().clone());
    let view = view.downcast().expect("the search page");
    window.simulate_resize(size(px(1440.0), px(1400.0)));
    window.run_until_parked();
    (view, window)
}

#[gpui::test]
fn an_answer_is_told_apart_by_what_is_in_the_library(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (view, window) = show(&app, SearchPath::everything("rust"), cx);
    let model = view.read_with(window, |view, _| view.results.clone());
    assert_eq!((model.vault.len(), model.network.len()), (1, 1));
    let line = model.source_line.as_ref().expect("the pass has ended");
    assert_eq!((line.sources, line.unavailable), (2, 1));
}

#[gpui::test]
fn a_tag_narrows_the_answer_and_clear_brings_it_back(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (view, window) = show(&app, SearchPath::everything("server"), cx);
    let count =
        |window: &mut VisualTestContext| view.read_with(window, |view, _| view.results.count);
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

const FIRST_APP: &str = "search.for.github.com/rabbyte/minecraft";

fn parent_on_the_page(
    app: &Entity<AppModel>,
    window: &VisualTestContext,
) -> Option<String> {
    app.read_with(window, |app, _| match app.route() {
        Route::Extensions { app, .. } => Some(app.namespace.clone()),
        _ => None,
    })
}

#[gpui::test]
fn a_row_under_for_opens_the_extensions_of_its_app(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (_, window) = show(&app, SearchPath::everything("minecraft"), cx);
    click(window, FIRST_APP);
    let opened = parent_on_the_page(&app, window);
    assert_eq!(opened.as_deref(), Some("github.com/rabbyte/minecraft"));
}

#[gpui::test]
fn enter_opens_the_first_app_of_the_field_and_escape_empties_it(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (view, window) = show(&app, SearchPath::everything("server"), cx);
    let field = view.read_with(window, |view, _| view.app_filter.clone());
    window.update(|window, cx| field.update(cx, |field, cx| field.focus(window, cx)));
    window.simulate_input("mine");
    window.run_until_parked();
    let named = |window: &VisualTestContext| {
        view.read_with(window, |view, _| view.apps.apps[0].app.name.clone())
    };
    assert_eq!(named(window), "Minecraft Server");
    window.simulate_keystrokes("escape");
    let typed = field.read_with(window, |field, _| field.value().to_string());
    assert_eq!(typed, "");
    window.simulate_input("mine");
    window.simulate_keystrokes("enter");
    window.run_until_parked();
    let opened = parent_on_the_page(&app, window);
    assert_eq!(opened.as_deref(), Some("github.com/rabbyte/minecraft"));
}

#[gpui::test]
async fn the_types_of_an_app_that_is_not_in_the_library_are_read(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    app.update(cx, |app, _| app.demo = false);
    let parent = "github.com%2Facme%2Fbuilder";
    core.route(
        Method::Get,
        &format!("/v0/arrow/{parent}"),
        json!({
            "namespace": "github.com/acme/builder", "name": "Builder", "description": "",
            "state": "absent", "user_installed": false,
            "accepts": [{"key": "mod", "label": "Mod", "plural": "Mods"}]
        }),
    );
    core.route(
        Method::Get,
        &format!("/v0/arrow/{parent}/manifest"),
        json!({
            "namespace": "github.com/acme/builder", "name": "Builder", "tags": null,
            "variables": [], "targets": {}, "manifest": {}
        }),
    );
    let path = SearchPath {
        app: Some(AppInField {
            namespace: "github.com/acme/builder".into(),
            name: "Builder".into(),
            icon: None,
            accepts: Vec::new(),
        }),
        words: String::new(),
    };
    let (view, window) = show(&app, path, cx);
    let types = |view: &SearchView| view.path.app.as_ref().map_or(0, |app| app.accepts.len());
    wait_for(&view, window, |view| types(view) == 1).await;
}
