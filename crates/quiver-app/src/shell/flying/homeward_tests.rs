use std::sync::Arc;
use std::time::Duration;

use gpui::{px, size, Context, TestAppContext, VisualTestContext};
use quiver_state::core_api::{ApiResult, Method};
use quiver_state::domain::{
    ArrowState, DownloadJob, DownloadQueue, DownloadStage, RuntimeUpdate, LOCAL_CONNECTION_ID,
};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::queries::QueryState;
use serde_json::json;
use tokio::sync::Notify;

use super::super::testing::{move_to, open, open_with, press, WIDTH};
use super::testing::*;
use crate::model::{banner_place, AppModel, Route};
use crate::views::search::session::session;
use crate::views::starting::testing::core_app;

#[gpui::test]
async fn going_back_returns_the_picture_to_its_card(cx: &mut TestAppContext) {
    let (app, cx) = pressed(cx).await;
    draw_after(OUTWARD, cx);
    let banner = bounds(BANNER, cx);
    go_back(&app, cx);
    assert_eq!(bounds(PICTURE, cx), banner);
    draw_after(HALFWAY, cx);
    assert!(is_flying(&app, cx));
    draw_after(BACK - HALFWAY, cx);
    assert!(!is_flying(&app, cx));
    assert_eq!(
        app.read_with(cx, |app, _| app.route().clone()),
        Route::Library
    );
}

#[gpui::test]
async fn what_a_card_shows_by_now_flies_back_with_its_picture(cx: &mut TestAppContext) {
    let (app, cx) = pressed(cx).await;
    draw_after(OUTWARD, cx);
    move_to(0.0, 0.0, cx);
    app.read_with(cx, |app, _| {
        app.services.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: "github.com/rabbyte/factorio".into(),
            state: ArrowState::Running,
            ..RuntimeUpdate::default()
        });
    });
    cx.run_until_parked();
    go_back(&app, cx);
    assert_eq!(bounds(OVERLAY, cx), bounds(PICTURE, cx));
    draw_after(HALFWAY, cx);
    assert_eq!(bounds(OVERLAY, cx), bounds(PICTURE, cx));
    draw_after(BACK - HALFWAY, cx);
    assert!(!is_flying(&app, cx));
    let (overlay, card) = (bounds(OVERLAY, cx), bounds(CARD, cx));
    assert_eq!(
        (overlay.origin, overlay.size.width),
        (card.origin, card.size.width)
    );
    assert!(is_whole(overlay));
}

#[gpui::test]
async fn a_card_that_is_no_longer_on_the_screen_gets_nothing_back(cx: &mut TestAppContext) {
    const TOO_LOW_FOR_THE_CARD: f32 = 150.0;
    let (app, cx) = pressed(cx).await;
    draw_after(OUTWARD, cx);
    cx.simulate_resize(size(px(WIDTH), px(TOO_LOW_FOR_THE_CARD)));
    go_back(&app, cx);
    assert!(!is_flying(&app, cx));
}

#[gpui::test]
async fn a_picture_returns_to_every_list_that_is_there(cx: &mut TestAppContext) {
    for (page, card) in [
        (Route::Home, HOME_CARD),
        (Route::Library, CARD),
        (Route::Recommended, POPULAR_CARD),
        (search(), SEARCH_CARD),
    ] {
        let (app, window) = open(cx).await;
        opened_from(page, card, &app, window);
        go_back(&app, window);
        assert!(is_flying(&app, window), "{card}");
        draw_after(BACK, window);
        assert!(!is_flying(&app, window), "{card}");
        assert!(is_on_the_page(card, &app, window), "{card}");
    }
}

#[gpui::test]
async fn a_list_that_still_loads_gets_no_picture_and_none_once_it_is_there(
    cx: &mut TestAppContext
) {
    for (page, card) in [
        (Route::Home, HOME_CARD),
        (Route::Library, CARD),
        (Route::Recommended, POPULAR_CARD),
    ] {
        let (app, window) = open(cx).await;
        opened_from(page, card, &app, window);
        app.update(window, |app, cx| {
            app.services.arrows.reset();
            app.home.store().set(QueryState {
                loading: true,
                ..QueryState::default()
            });
            app.back(cx);
        });
        draw_after(Duration::ZERO, window);
        let seen = (is_flying(&app, window), is_on_the_page(card, &app, window));
        assert_eq!(seen, (false, false), "{card}");
        app.read_with(window, |app, _| {
            crate::demo::seed(app);
            make_popular(app);
        });
        draw_after(Duration::ZERO, window);
        let seen = (is_flying(&app, window), is_on_the_page(card, &app, window));
        assert_eq!(seen, (false, true), "{card}");
    }
}

#[gpui::test]
async fn a_search_that_is_asked_again_gets_no_picture(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    app.read_with(cx, |app, _| crate::demo::seed(app));
    let (app, cx) = open_with(app, cx);
    opened_from(search(), SEARCH_CARD, &app, cx);
    let answer = Arc::new(Notify::new());
    let held = answer.clone();
    let os = quiver_platform::platform_key().replace('/', "%2F");
    let asked = format!("/v0/search?q={FACTORIO}&limit=100&os={os}");
    core.route_fn(Method::Get, &asked, move |_| {
        let held = held.clone();
        async move {
            held.notified().await;
            let found = json!({"namespace": "github.com/rabbyte/factorio", "name": "Factorio"});
            let data = Some(json!([found]));
            Ok(ApiResult { status: 200, data })
        }
    });
    app.update(cx, |app, cx| {
        app.demo = false;
        app.back(cx);
    });
    draw_after(Duration::ZERO, cx);
    let is_there = |cx: &VisualTestContext| is_on_the_page(SEARCH_CARD, &app, cx);
    assert_eq!((is_flying(&app, cx), is_there(cx)), (false, false));
    let results = cx.update(|_, cx| session(cx)).store.store().clone();
    let mut changes = results.subscribe();
    answer.notify_one();
    while results.read(|search| search.local.is_empty()) {
        changes.changed().await.unwrap();
    }
    draw_after(Duration::ZERO, cx);
    draw_after(Duration::ZERO, cx);
    assert_eq!((is_flying(&app, cx), is_there(cx)), (false, true));
}

type Leave = fn(&mut AppModel, &mut Context<AppModel>);

#[gpui::test]
async fn whatever_leads_to_a_page_with_the_card_flies_it_home(cx: &mut TestAppContext) {
    let leaves: [(&str, Leave, &str); 2] = [
        (
            "the same list",
            |app, cx| app.navigate(Route::Library, cx),
            CARD,
        ),
        (
            "another list",
            |app, cx| app.navigate(Route::Home, cx),
            HOME_CARD,
        ),
    ];
    for (name, leave, card) in leaves {
        let (app, window) = open(cx).await;
        opened_from(Route::Library, CARD, &app, window);
        app.update(window, leave);
        for span in [Duration::ZERO, HALFWAY] {
            draw_after(span, window);
            assert!(is_flying(&app, window), "{name}");
        }
        draw_after(BACK - HALFWAY, window);
        assert!(!is_flying(&app, window), "{name}");
        assert!(is_on_the_page(card, &app, window), "{name}");
    }
}

#[gpui::test]
async fn forward_flies_home_to_a_list_and_never_into_a_page(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    opened_from(Route::Library, CARD, &app, cx);
    app.update(cx, |app, cx| app.navigate(Route::Library, cx));
    let moves: [(Leave, bool); 4] = [
        (AppModel::back, false),
        (AppModel::forward, true),
        (AppModel::back, false),
        (AppModel::back, true),
    ];
    for (step, (turn, flies)) in moves.into_iter().enumerate() {
        draw_after(Duration::ZERO, cx);
        draw_after(OUTWARD, cx);
        app.update(cx, turn);
        draw_after(Duration::ZERO, cx);
        assert_eq!(is_flying(&app, cx), flies, "{step}");
    }
    draw_after(OUTWARD, cx);
    app.update(cx, |app, cx| app.forward(cx));
    draw_after(Duration::ZERO, cx);
    assert!(!is_flying(&app, cx));
}

#[gpui::test]
async fn nothing_flies_into_the_page_of_another_arrow(cx: &mut TestAppContext) {
    let another = || Route::arrow("github.com/rabbyte/minecraft");
    let leaves: [(&str, Leave); 4] = [
        ("back", AppModel::back),
        ("forward", AppModel::forward),
        ("a link", |app, cx| {
            app.navigate(Route::arrow("github.com/rabbyte/redis"), cx);
        }),
        ("a replacement", |app, cx| {
            app.replace(Route::arrow("github.com/rabbyte/redis"), cx);
        }),
    ];
    for (name, leave) in leaves {
        let (app, window) = open(cx).await;
        app.update(window, |app, cx| {
            app.navigate(another(), cx);
            app.navigate(Route::arrow("github.com/rabbyte/factorio"), cx);
            app.navigate(another(), cx);
            app.back(cx);
        });
        draw_after(Duration::ZERO, window);
        let banner = banner_place("github.com/rabbyte/factorio");
        assert!(is_on_the_page(&banner, &app, window), "{name}");
        app.update(window, leave);
        assert!(!is_flying(&app, window), "{name}");
    }
}

#[gpui::test]
async fn a_page_without_the_card_gets_no_picture(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    opened_from(Route::Library, CARD, &app, cx);
    app.update(cx, |app, cx| app.navigate(Route::Collections, cx));
    draw_after(Duration::ZERO, cx);
    assert!(!is_flying(&app, cx));
}

#[gpui::test]
async fn a_card_that_the_edge_cuts_gets_nothing_back(cx: &mut TestAppContext) {
    let (app, cx) = library(cx).await;
    let middle = bounds(CARD, cx).center().y;
    press(CARD, cx);
    for span in [Duration::ZERO, Duration::ZERO, OUTWARD] {
        draw_after(span, cx);
    }
    cx.simulate_resize(size(px(WIDTH), middle));
    go_back(&app, cx);
    assert!(is_on_the_page(CARD, &app, cx));
    assert!(!is_flying(&app, cx));
}

fn job(
    slug: &str,
    stage: DownloadStage,
) -> DownloadJob {
    let finished_at = (stage == DownloadStage::Done).then(|| "2026-12-24T09:30:00Z".into());
    DownloadJob {
        id: slug.into(),
        namespace: format!("github.com/rabbyte/{slug}"),
        stage,
        position: finished_at.is_none().then_some(0),
        finished_at,
        ..DownloadJob::default()
    }
}

#[gpui::test]
async fn a_download_that_moved_on_its_page_gets_its_picture_back(cx: &mut TestAppContext) {
    const CURRENT: &str = "downloads.current.banner";
    for (pressed, slug, stage, lands_on) in [
        (
            CURRENT,
            "caddy",
            DownloadStage::Done,
            "downloads.tile.caddy",
        ),
        (
            "downloads.tile.minecraft",
            "minecraft",
            DownloadStage::Downloading,
            "downloads.current:github.com/rabbyte/minecraft",
        ),
    ] {
        let (app, window) = open(cx).await;
        opened_from(Route::Downloads, pressed, &app, window);
        app.read_with(window, |app, _| {
            let queue = DownloadQueue {
                paused: false,
                jobs: vec![job(slug, stage)],
            };
            app.services.downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        });
        window.run_until_parked();
        go_back(&app, window);
        assert!(is_flying(&app, window), "{slug}");
        draw_after(BACK, window);
        assert!(!is_flying(&app, window), "{slug}");
        assert!(is_on_the_page(lands_on, &app, window), "{slug}");
    }
}

fn with_versions(
    versions: &[&str],
    app: &AppModel,
) {
    let row = |version: &&str| ArrowCatalogRecord {
        namespace: format!("github.com/rabbyte/factorio@{version}"),
        name: "Factorio".into(),
        ..ArrowCatalogRecord::default()
    };
    let rows: Vec<_> = versions.iter().map(row).collect();
    app.services.arrows.set_catalog(&rows);
    make_popular(app);
}

#[gpui::test]
async fn a_card_with_a_version_and_one_without_find_each_other(cx: &mut TestAppContext) {
    const STABLE: &str = "library.tile.github.com/rabbyte/factorio@stable";
    const NIGHTLY: &str = "library.tile.github.com/rabbyte/factorio@nightly";
    const POPULAR: &str = "recommended.tile.github.com/rabbyte/factorio@stable";
    const ONE: &[&str] = &["stable"];
    const BOTH: &[&str] = &["nightly", "stable"];
    const OTHER: &[&str] = &["nightly"];
    let popular = Route::Recommended;
    for (from, card, rows, to, lands_on) in [
        (Route::Library, STABLE, [BOTH, BOTH], Route::Library, STABLE),
        (
            Route::Library,
            STABLE,
            [BOTH, BOTH],
            popular.clone(),
            POPULAR_CARD,
        ),
        (
            Route::Library,
            STABLE,
            [BOTH, OTHER],
            Route::Library,
            NIGHTLY,
        ),
        (popular, POPULAR, [ONE, ONE], Route::Library, STABLE),
    ] {
        let [before, after] = rows;
        let (app, window) = open(cx).await;
        app.read_with(window, |app, _| with_versions(before, app));
        opened_from(from, card, &app, window);
        app.update(window, |app, cx| {
            with_versions(after, app);
            app.navigate(to, cx);
        });
        draw_after(Duration::ZERO, window);
        assert!(is_flying(&app, window), "{lands_on}");
        draw_after(BACK - Duration::from_millis(1), window);
        assert!(is_flying(&app, window), "{lands_on}");
        let picture = bounds(PICTURE, window).center();
        let card = app.read_with(window, |app, _| app.flight.place_of(lands_on));
        let left = picture - card.expect(lands_on).center();
        assert!(left.magnitude() < 1.0, "{lands_on}: {left:?}");
    }
}

#[gpui::test]
async fn a_card_in_other_capitals_is_the_card_of_the_arrow(cx: &mut TestAppContext) {
    const CAPITALS: &str = "library.tile.github.com/Rabbyte/Factorio@stable";
    let (app, cx) = open(cx).await;
    app.read_with(cx, |app, _| make_popular(app));
    opened_from(Route::Library, CARD, &app, cx);
    app.update(cx, |app, cx| {
        app.services.arrows.set_catalog(&[ArrowCatalogRecord {
            namespace: "github.com/Rabbyte/Factorio@stable".into(),
            name: "Factorio".into(),
            ..ArrowCatalogRecord::default()
        }]);
        app.navigate(Route::Library, cx);
    });
    draw_after(Duration::ZERO, cx);
    assert!(is_flying(&app, cx));
    draw_after(BACK, cx);
    assert!(is_on_the_page(CAPITALS, &app, cx));
}

#[gpui::test]
async fn a_second_card_of_the_arrow_keeps_its_badge_meanwhile(cx: &mut TestAppContext) {
    const FIRST: &str = "home.recents.tile.github.com/rabbyte/minecraft";
    const SECOND: &str = "home.library.tile.github.com/rabbyte/minecraft";
    const NARROWER: f32 = WIDTH - 200.0;
    let (app, cx) = open(cx).await;
    opened_from(Route::Home, FIRST, &app, cx);
    cx.simulate_resize(size(px(NARROWER), px(TALL)));
    go_back(&app, cx);
    draw_after(HALFWAY, cx);
    assert!(is_flying(&app, cx));
    let first = bounds("home.recents.tile.github.com/rabbyte/minecraft.overlay", cx);
    assert_eq!(first, bounds(PICTURE, cx));
    let badge = bounds("home.library.tile.github.com/rabbyte/minecraft.overlay", cx);
    let card = app.read_with(cx, |app, _| app.flight.place_of(SECOND));
    assert_eq!(Some(badge), card);
}
