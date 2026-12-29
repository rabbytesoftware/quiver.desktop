mod waiting_pass;

use gpui::{point, Modifiers, MouseButton, TestAppContext};

use super::*;
use crate::demo::testing::add_extensions;
use crate::model::Route;
use crate::views::arrow_page::testing::{page_of, page_shown, PageRig};
use crate::views::starting::testing::{press, wait_for, GAME};
use quiver_state::core_api::{FakeCoreApi, Method};
use serde_json::json;

const APP: &str = "github.com/rabbyte/minecraft";
const FAR: f32 = 40.0;

async fn bare_page(cx: &mut TestAppContext) -> PageRig<'_> {
    let app = crate::views::showing::app_of_the_boards(cx).await;
    page_of(app, FakeCoreApi::new(), APP, cx)
}

async fn app_page(cx: &mut TestAppContext) -> PageRig<'_> {
    let app = crate::views::showing::app_of_the_boards(cx).await;
    app.read_with(cx, |app, _| add_extensions(app));
    page_of(app, FakeCoreApi::new(), APP, cx)
}

fn section(rig: &PageRig<'_>) -> Entity<Extensions> {
    rig.page
        .read_with(rig.window, |page, _| page.extensions.clone())
}

fn shelf(rig: &PageRig<'_>) -> Rc<ExtensionShelf> {
    section(rig).read_with(rig.window, |section, _| section.shelf.clone())
}

fn type_words(
    rig: &mut PageRig<'_>,
    words: &str,
) {
    press(rig.window, FIELD);
    rig.window.simulate_input(words);
    rig.window.run_until_parked();
}

#[gpui::test]
async fn typing_looks_among_the_extensions_of_the_app(cx: &mut TestAppContext) {
    let mut rig = app_page(cx).await;
    let before = shelf(&rig);
    type_words(&mut rig, "biomes");
    let found = shelf(&rig);
    let names: Vec<&str> = found.cards.iter().map(|card| card.name.as_str()).collect();
    assert_eq!(names.len(), 1);
    assert!(names[0].starts_with("Better Biomes"));
    assert_eq!(found.link, None);
    rig.window.simulate_keystrokes("escape");
    rig.window.run_until_parked();
    assert_eq!(shelf(&rig), before);
}

#[gpui::test]
async fn a_kind_narrows_what_was_found(cx: &mut TestAppContext) {
    let mut rig = app_page(cx).await;
    type_words(&mut rig, "s");
    assert_eq!(shelf(&rig).chosen, 0);
    press(rig.window, "arrow.extensions.kind.world");
    rig.window.run_until_parked();
    let shown = shelf(&rig);
    let names: Vec<&str> = shown.cards.iter().map(|card| card.name.as_str()).collect();
    assert_eq!((shown.chosen, names), (2, vec!["Sky Islands"]));
}

#[gpui::test]
async fn the_cross_clears_the_field(cx: &mut TestAppContext) {
    let mut rig = app_page(cx).await;
    let before = shelf(&rig);
    type_words(&mut rig, "biomes");
    press(rig.window, "arrow.extensions-clear");
    rig.window.run_until_parked();
    assert_eq!(shelf(&rig), before);
}

#[gpui::test]
async fn enter_and_the_link_go_on_to_the_search_page(cx: &mut TestAppContext) {
    let mut rig = app_page(cx).await;
    type_words(&mut rig, "a");
    let words = |rig: &PageRig<'_>| {
        let route = rig
            .app
            .read_with(rig.window, |model, _| model.route().clone());
        match route {
            Route::Extensions { app, words } => Some((app.namespace, words)),
            _ => None,
        }
    };
    let expected = Some((APP.to_owned(), "a".to_owned()));
    press(rig.window, OPEN_IN_SEARCH);
    assert_eq!(words(&rig), expected);
    rig.app.update(rig.window, |model, cx| {
        model.navigate(Route::arrow(APP), cx);
    });
    press(rig.window, FIELD);
    rig.window.simulate_keystrokes("enter");
    assert_eq!(words(&rig), expected);
}

#[gpui::test]
async fn the_header_goes_on_below_itself_when_the_window_is_narrow(cx: &mut TestAppContext) {
    for (width, is_one_line) in [(1440.0, true), (800.0, false)] {
        let mut rig = app_page(cx).await;
        rig.in_a_window_of(width);
        type_words(&mut rig, "s");
        let mut bounds = |id| rig.window.debug_bounds(id).unwrap();
        let (page, field) = (bounds("arrow.hero"), bounds(FIELD));
        let kind = bounds("arrow.extensions.kind.world");
        assert!(field.right() <= page.right(), "{width}");
        assert!(kind.right() <= page.right(), "{width}");
        assert_eq!(field.top() < kind.bottom(), is_one_line, "{width}");
    }
}

#[gpui::test]
async fn a_card_of_an_extension_is_not_picked_up(cx: &mut TestAppContext) {
    let mut rig = app_page(cx).await;
    type_words(&mut rig, "biomes");
    let card = "arrow.extensions.tile.github.com/blockworks/better-biomes";
    let from = rig.window.debug_bounds(card).unwrap().center();
    let to = from + point(px(FAR), px(0.0));
    rig.window
        .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    rig.window
        .simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    rig.window.run_until_parked();
    assert!(!rig.window.update(|_, cx| cx.has_active_drag()));
}

#[gpui::test]
async fn an_app_without_extensions_has_no_section_until_one_is_there(cx: &mut TestAppContext) {
    let rig = bare_page(cx).await;
    assert_eq!(rig.window.debug_bounds(FIELD), None);
    rig.app.read_with(rig.window, |app, _| add_extensions(app));
    rig.window.run_until_parked();
    assert!(rig.window.debug_bounds(FIELD).is_some());
}

const EXTENSION: &str = "github.com/acme/maps@stable";
const WORDS: &str = "biomes";
const PLATFORM: &str = "/v0/system/platform";
const BIOMES: &str = "/v0/search?q=biomes&limit=100&extends=github.com%2Facme%2Fgame";

async fn page_with_extensions(cx: &mut TestAppContext) -> PageRig<'_> {
    let accepts = json!([{"key": "maps", "label": "Map", "plural": "Maps"}]);
    let rows = [(GAME, None), (EXTENSION, Some(GAME))];
    page_shown(&rows, json!({ "accepts": accepts }), cx).await
}

fn finds(
    core: &FakeCoreApi,
    path: &str,
    name: &str,
) {
    let found = json!([{
        "namespace": format!("github.com/acme/{name}"), "name": name, "known": true,
        "extends": "github.com/acme/game", "extension_type": "maps"
    }]);
    core.route(Method::Get, path, found);
}

fn names(section: &Extensions) -> Vec<String> {
    let cards = section.shelf.cards.iter();
    cards.map(|card| card.name.clone()).collect()
}

#[gpui::test]
async fn an_open_search_for_extensions_searches_again_on_another_host(cx: &mut TestAppContext) {
    let mut rig = page_with_extensions(cx).await;
    let core = rig.core.clone();
    finds(&core, BIOMES, "biomes-here");
    let section = section(&rig);
    type_words(&mut rig, WORDS);
    wait_for(&section, rig.window, |section| {
        names(section) == ["biomes-here"]
    })
    .await;
    finds(&core, BIOMES, "biomes-there");
    core.set_active_host("lab");
    core.route(Method::Get, PLATFORM, json!({"platform": "darwin/arm64"}));
    rig.app
        .read_with(rig.window, |app, _| app.services.host.enter("lab"));
    wait_for(&section, rig.window, |section| {
        names(section) == ["biomes-there"]
    })
    .await;
    let typed = section.read_with(rig.window, |section, cx| section.field.read(cx).value());
    assert_eq!(typed.as_ref(), WORDS);
    assert_eq!(core.calls_to(Method::Get, BIOMES), 2);
}
