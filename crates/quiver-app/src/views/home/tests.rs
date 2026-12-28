use gpui::{px, size, TestAppContext, VisualTestContext};

use quiver_state::domain::{DownloadJob, DownloadQueue, DownloadStage, Home, LOCAL_CONNECTION_ID};
use quiver_state::library::ListedArrow;
use quiver_state::shell::SidebarPresence;

use super::*;
use crate::demo::testing::fill_library;
use crate::demo::{apply_scenario, Scenario};
use crate::views::listing::testing::{go_to, made_for, recommend, LINUX, MAC};
use crate::views::showing::{app_of_the_boards, click, show};
use crate::views::sidebar::testing::record;
use crate::views::starting::testing::core_app;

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

#[gpui::test]
async fn the_row_of_the_large_card_is_as_high_as_the_block_of_its_job(cx: &mut TestAppContext) {
    const AROUND_THE_PAGE: f32 = 88.0;
    const HIGH: f32 = 3200.0;
    let app = app_of_the_boards(cx).await;
    app.update(cx, |app, _| app.shell.sidebar = SidebarPresence::Hidden);
    let shown = app.clone();
    let (view, window) = show(cx, |cx| HomeView::new(shown, cx));
    let hero = view.read_with(window, |view, _| view.model.popular.hero.clone());
    let namespace = TileInput::from_listed(&hero.unwrap()).namespace;
    let widths = [700.0, 761.0, 900.0, 901.0, 1152.0];
    let totals = [Some(168_000_000), None];
    for (card, total) in widths
        .into_iter()
        .flat_map(|card| totals.map(|total| (card, total)))
    {
        let waiting = DownloadJob {
            id: "job-1".into(),
            namespace: namespace.clone(),
            stage: DownloadStage::Queued,
            position: Some(0),
            total,
            ..DownloadJob::default()
        };
        let queue = DownloadQueue {
            jobs: vec![waiting],
            ..DownloadQueue::default()
        };
        app.read_with(window, |app, _| {
            let downloads = &app.services.downloads;
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        });
        window.simulate_resize(size(px(card + AROUND_THE_PAGE), px(HIGH)));
        window.run_until_parked();
        let width = window.debug_bounds("home.featured").unwrap().size.width;
        assert_eq!(width, px(card));
        let row = ["progress-block", "home.featured.details"]
            .map(|part| window.debug_bounds(part).unwrap().size);
        assert_eq!(row[0].height, px(44.0), "{total:?} at {card}");
        assert_eq!(row[1], size(px(44.0), px(44.0)), "{total:?} at {card}");
    }
}

fn popular(view: &HomeView) -> (Option<String>, Vec<String>) {
    let name = |listed: &ListedArrow| listed.found.name.clone();
    let shelf = &view.model.popular;
    (
        shelf.hero.as_ref().map(name),
        shelf.preview.iter().map(name).collect(),
    )
}

#[gpui::test]
async fn the_large_card_and_popular_follow_the_switch_and_the_host_while_they_are_shown(
    cx: &mut TestAppContext
) {
    let (app, core) = core_app(cx).await;
    let mut arrows = vec![made_for("mac", &[MAC])];
    arrows.extend((0..6).map(|number| made_for(&format!("linux-{number}"), &[LINUX])));
    arrows.push(made_for("unknown", &[]));
    recommend(&app, &arrows, cx);
    go_to(&app, &core, LOCAL_CONNECTION_ID, LINUX, cx).await;
    let shown = app.clone();
    let (view, window) = show(cx, |cx| HomeView::new(shown, cx));
    let on_linux: Vec<String> = (0..6).map(|number| format!("linux-{number}")).collect();
    let everything: Vec<String> = arrows[..6].iter().map(|it| it.name.clone()).collect();
    let read = |window: &mut VisualTestContext| view.read_with(window, |view, _| popular(view));
    assert_eq!(read(window), (Some("linux-0".into()), on_linux.clone()));
    for (is_listed, wanted) in [
        (true, (Some("mac".into()), everything)),
        (false, (Some("linux-0".into()), on_linux)),
    ] {
        app.update(window, |app, cx| app.list_unfit(is_listed, cx));
        window.run_until_parked();
        assert_eq!(read(window), wanted);
    }
    go_to(&app, &core, "lab", MAC, window).await;
    let on_the_mac = ["mac", "unknown"].map(str::to_owned).to_vec();
    assert_eq!(read(window), (Some("mac".into()), on_the_mac));
}

#[gpui::test]
async fn a_shelf_that_nothing_fits_goes_and_what_the_library_has_stays(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    recommend(&app, &[made_for("mac", &[MAC])], cx);
    go_to(&app, &core, LOCAL_CONNECTION_ID, LINUX, cx).await;
    let shown = app.clone();
    let (view, window) = show(cx, |cx| HomeView::new(shown, cx));
    let read = |window: &mut VisualTestContext| {
        view.read_with(window, |view, _| {
            let is_there = view.model.sections.contains(&HomeSection::Popular);
            (is_there, popular(view))
        })
    };
    assert_eq!(read(window), (false, (None, vec![])));
    let kept = record("github.com/acme/mac@stable", "mac");
    app.read_with(window, |app, _| app.services.arrows.set_catalog(&[kept]));
    window.run_until_parked();
    let mac = "mac".to_owned();
    assert_eq!(read(window), (true, (Some(mac.clone()), vec![mac])));
}
