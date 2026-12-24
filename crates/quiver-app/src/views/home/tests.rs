use gpui::{TestAppContext, VisualTestContext};

use quiver_state::core_api::Method;
use quiver_state::domain::Home;
use serde_json::json;

use super::*;
use crate::demo::apply_scenario;
use crate::demo::testing::fill_library;
use crate::views::showing::{app_of_the_boards, click, is_shown, show};
use crate::views::starting::testing::core_app;

#[gpui::test]
fn every_link_of_discover_goes_to_its_page(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let shown = app.clone();
    let (_, window) = show(cx, |cx| HomeView::new(shown, cx));
    for (link, page) in [
        ("home.popular.browse-all", Route::Recommended),
        ("home.library.view-all", Route::Library),
        ("home.collections.view-all", Route::Collections),
        (
            "home.featured.details",
            Route::arrow("github.com/aetherforge/terraria-server"),
        ),
    ] {
        click(window, link);
        let route = app.read_with(window, |app, _| app.route().clone());
        assert_eq!(route, page, "{link}");
    }
}

#[gpui::test]
fn a_tag_narrows_popular_and_leaves_the_large_card(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let (view, window) = show(cx, |cx| HomeView::new(app, cx));
    click(window, "home.chip.game");
    let category = view.read_with(window, |view, _| view.category.clone());
    assert_eq!(category.as_deref(), Some("game"));
    assert!(is_shown(window, "home.featured"));
    click(window, "home.chip.all");
    assert_eq!(
        view.read_with(window, |view, _| view.category.clone()),
        None
    );
}

#[gpui::test]
fn discover_names_the_featured_arrow_for_its_colours(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let shown = app.clone();
    let (view, window) = show(cx, |cx| HomeView::new(shown, cx));
    let featured = view.read_with(window, |view, _| view.model.art());
    assert!(featured.is_some());
    assert_eq!(app.read_with(window, |app, _| app.named_art()), featured);
}

#[gpui::test]
fn a_device_with_nothing_yet_leads_to_the_search(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    app.read_with(cx, |app, _| {
        apply_scenario(app, "empty");
        app.home
            .store()
            .update(|home| home.data = Some(Home::default()));
    });
    let shown = app.clone();
    let (view, window) = show(cx, |cx| HomeView::new(shown, cx));
    view.read_with(window, |view, _| {
        let followed = view.followed.store();
        followed.update(|read| read.data = Some(vec![]));
    });
    window.run_until_parked();
    click(window, "home.empty.search");
    let route = app.read_with(window, |app, _| app.route().clone());
    let query = String::new();
    assert_eq!(route, Route::Search { query });
}

#[gpui::test]
fn discover_follows_the_library_without_being_opened_again(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx);
    let shown = app.clone();
    let (view, window) = show(cx, |cx| HomeView::new(shown, cx));
    let first = |window: &mut VisualTestContext| {
        view.read_with(window, |view, _| view.model.library_preview[0].name.clone())
    };
    let before = first(window);
    app.read_with(window, |app, _| fill_library(app, 1));
    window.run_until_parked();
    assert_ne!(first(window), before);
}

#[gpui::test]
async fn both_buttons_of_the_large_card_ask_core(cx: &mut TestAppContext) {
    const FEATURED: &str = "github.com%2Faetherforge%2Fterraria-server%40v1";
    let (app, core) = core_app(cx);
    app.read_with(cx, |app, _| crate::demo::seed(app));
    let paths = [
        format!("/v0/arrow/{FEATURED}"),
        format!("/v0/runtime/{FEATURED}/install"),
    ];
    for path in &paths {
        core.route_status(Method::Post, path, 202, None);
    }
    let host = app.read_with(cx, |app, _| app.services.host.platform());
    let platform = host.unwrap_or_default();
    let detail = json!({
        "namespace": "github.com/aetherforge/terraria-server@v1", "name": "Terraria Server",
        "description": "", "state": "absent", "user_installed": false
    });
    core.route(Method::Get, &paths[0], detail);
    let manifest = json!({
        "namespace": "github.com/aetherforge/terraria-server", "name": "Terraria Server",
        "tags": null, "variables": [], "manifest": {},
        "targets": { platform: {
            "requirements": {"cpu_cores": 1, "memory_gb": 1, "disk_gb": 1}, "methods": null,
            "lifecycle": {"install": [], "update": [], "execute": [], "stop": [], "uninstall": []}
        }}
    });
    core.route(
        Method::Get,
        &format!("/v0/arrow/{FEATURED}/manifest"),
        manifest,
    );
    let shown = app.clone();
    let (_, window) = show(cx, |cx| HomeView::new(shown, cx));
    let buttons = ["home.featured.add-to-library", "home.featured.install"];
    for (button, path) in buttons.into_iter().zip(&paths) {
        click(window, button);
        core.wait_call(Method::Post, path).await;
    }
}
