use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualTestContext};
use quiver_state::core_api::Method;
use quiver_state::search::{AppInField, SearchPath, LOCAL_DEBOUNCE_MS};
use quiver_state::settings::RemoteControl;
use quiver_state::sidebar::OverviewEvent;
use serde_json::json;

use crate::model::{AppModel, Route};
use crate::views::sidebar::testing::{open, open_with_core, press};
use crate::views::sidebar::Sidebar;
use crate::views::starting::testing::wait_for;

const PLACE: &str = "github.com/a/b";

fn brave() -> AppInField {
    AppInField {
        namespace: "github.com/acme/brave@stable".into(),
        name: "Brave".into(),
        icon: None,
        accepts: Vec::new(),
    }
}

fn go_to(
    route: Route,
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.update(cx, |app, cx| app.navigate(route, cx));
    cx.run_until_parked();
}

fn type_words(
    words: &str,
    cx: &mut VisualTestContext,
) {
    cx.simulate_input(words);
    let pause = Duration::from_millis(LOCAL_DEBOUNCE_MS);
    cx.executor().advance_clock(pause);
    cx.run_until_parked();
}

fn route_of(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> Route {
    app.read_with(cx, |app, _| app.route().clone())
}

fn field(
    sidebar: &Entity<Sidebar>,
    cx: &VisualTestContext,
) -> (SearchPath, String) {
    sidebar.read_with(cx, |sidebar, cx| {
        let search = &sidebar.search;
        let words = search.input.read(cx).value().to_string();
        (search.path.clone(), words)
    })
}

#[gpui::test]
async fn typing_on_the_page_of_an_apps_extensions_stays_in_the_app(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    go_to(Route::results(SearchPath::in_app(brave(), "")), &app, cx);
    press("sidebar.search", cx);
    type_words("dark", cx);
    let dark = SearchPath::in_app(brave(), "dark");
    assert_eq!(route_of(&app, cx), Route::results(dark.clone()));
    assert_eq!(field(&sidebar, cx), (dark, "dark".to_owned()));
    app.update(cx, |app, cx| app.back(cx));
    assert_eq!(route_of(&app, cx), Route::Home);
}

#[gpui::test]
async fn backspace_and_the_clear_button_empty_the_words_and_then_leave_the_app(
    cx: &mut TestAppContext
) {
    let (app, sidebar, cx) = open(cx).await;
    let in_brave = |words: &str| Route::results(SearchPath::in_app(brave(), words));
    go_to(in_brave("d"), &app, cx);
    press("sidebar.search", cx);
    cx.simulate_keystrokes("end backspace");
    type_words("", cx);
    assert_eq!(route_of(&app, cx), in_brave(""));
    cx.simulate_keystrokes("backspace");
    assert_eq!(route_of(&app, cx), Route::Home);
    assert_eq!(field(&sidebar, cx), Default::default());

    go_to(in_brave("dark"), &app, cx);
    press("sidebar.search-clear", cx);
    assert_eq!(route_of(&app, cx), in_brave(""));
    press("sidebar.search-clear", cx);
    assert_eq!(route_of(&app, cx), Route::Home);
}

#[gpui::test]
async fn a_general_search_opens_its_page_and_emptying_it_stays_there(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    press("sidebar.search", cx);
    type_words("git", cx);
    let results = Route::results(SearchPath::everything("git"));
    assert_eq!(route_of(&app, cx), results);
    press("sidebar.search-clear", cx);
    app.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    assert_eq!(route_of(&app, cx), results);
    assert_eq!(field(&sidebar, cx), Default::default());
}

#[gpui::test]
async fn leaving_an_apps_page_empties_the_field_and_a_general_search_keeps_its_words(
    cx: &mut TestAppContext
) {
    let (app, sidebar, cx) = open(cx).await;
    let general = SearchPath::everything("git");
    for (path, kept) in [
        (SearchPath::in_app(brave(), "dark"), SearchPath::default()),
        (general.clone(), general),
    ] {
        go_to(Route::results(path), &app, cx);
        go_to(Route::Library, &app, cx);
        let words = kept.words.clone();
        assert_eq!(field(&sidebar, cx), (kept, words));
    }
}

fn show_hosts(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.update(cx, |app, cx| {
        app.remote_control = RemoteControl::On;
        app.turn_overview(OverviewEvent::HostButton, cx);
    });
    cx.run_until_parked();
}

fn shows_hosts(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> bool {
    app.read_with(cx, |app, _| app.overview.is_open())
}

#[gpui::test]
async fn the_field_is_ready_when_the_hosts_open_and_a_search_leaves_them_open(
    cx: &mut TestAppContext
) {
    let (app, sidebar, cx) = open(cx).await;
    show_hosts(&app, cx);
    type_words("git", cx);
    let results = Route::results(SearchPath::everything("git"));
    assert_eq!(
        (route_of(&app, cx), shows_hosts(&app, cx)),
        (results.clone(), true)
    );
    cx.simulate_keystrokes("escape");
    assert_eq!(
        (route_of(&app, cx), shows_hosts(&app, cx)),
        (results, false)
    );
    assert_eq!(field(&sidebar, cx), Default::default());
}

#[gpui::test]
async fn closing_the_hosts_empties_the_field_before_it_searches(cx: &mut TestAppContext) {
    let (app, sidebar, cx) = open(cx).await;
    show_hosts(&app, cx);
    cx.simulate_input("git");
    app.update(cx, |app, cx| app.turn_overview(OverviewEvent::Back, cx));
    type_words("", cx);
    assert_eq!(route_of(&app, cx), Route::Home);
    assert_eq!(field(&sidebar, cx), Default::default());
}

#[gpui::test]
async fn enter_opens_the_arrow_that_was_named(cx: &mut TestAppContext) {
    let (core, sidebar, cx) = open_with_core(cx).await;
    let encoded = PLACE.replace('/', "%2F");
    let missing = format!("/v0/collection/{encoded}");
    core.route_error(Method::Get, &missing, 404, "not found");
    core.route(Method::Get, &format!("/v0/arrow/{encoded}"), json!({}));
    let app = sidebar.read_with(cx, |sidebar, _| sidebar.app.clone());
    press("sidebar.search", cx);
    cx.simulate_input(PLACE);
    cx.simulate_keystrokes("enter");
    wait_for(&app, cx, |app| *app.route() == Route::arrow(PLACE)).await;
}
