use gpui::{TestAppContext, VisualTestContext};

use quiver_state::domain::Home;

use super::*;
use crate::demo::testing::fill_library;
use crate::demo::{apply_scenario, Scenario};
use crate::views::showing::{app_of_the_boards, click, show};

#[gpui::test]
async fn every_link_of_discover_goes_to_its_page(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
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
async fn a_tag_narrows_popular_and_leaves_the_large_card(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let (view, window) = show(cx, |cx| HomeView::new(app, cx));
    let large = |window: &mut VisualTestContext| {
        view.read_with(window, |view, _| {
            let hero = view.model.popular.hero.as_ref();
            hero.map(|listed| listed.found.namespace.clone())
        })
    };
    let before = large(window);
    assert!(before.is_some());
    click(window, "home.chip.game");
    let category = view.read_with(window, |view, _| view.category.clone());
    assert_eq!(category.as_deref(), Some("game"));
    assert_eq!(large(window), before);
    click(window, "home.chip.all");
    assert_eq!(
        view.read_with(window, |view, _| view.category.clone()),
        None
    );
}

#[gpui::test]
async fn discover_names_the_featured_arrow_for_its_colours(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    let shown = app.clone();
    let (view, window) = show(cx, |cx| HomeView::new(shown, cx));
    let featured = view.read_with(window, |view, _| view.model.art());
    assert!(featured.is_some());
    assert_eq!(app.read_with(window, |app, _| app.named_art()), featured);
}

#[gpui::test]
async fn a_device_with_nothing_yet_leads_to_the_search(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
    app.read_with(cx, |app, _| {
        apply_scenario(app, Scenario::Empty);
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
async fn discover_follows_the_library_without_being_opened_again(cx: &mut TestAppContext) {
    let app = app_of_the_boards(cx).await;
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
