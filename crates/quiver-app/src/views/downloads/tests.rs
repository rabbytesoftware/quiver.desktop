use std::cell::Cell;
use std::time::Duration;

use gpui::{
    point, px, size, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext,
};
use quiver_state::core_api::{ApiError, FakeCoreApi, Method};
use quiver_state::domain::{
    DownloadFailure, DownloadJob, DownloadQueue, DownloadStage, DownloadVerb, LOCAL_CONNECTION_ID,
};
use quiver_state::theme::NamedArt;
use quiver_ui::install_menu;
use serde_json::json;

use super::*;
use crate::demo::downloads::seed;
use crate::views::showing::{
    click, is_shown, point_at, right_click, show_in_window, PicksFromTheMenu,
};
use crate::views::starting::testing::{core_app, press_key, wait_for, GAME};

const ACCEPTED: u16 = 202;
const MOVE_POSTGRES: &str = "/v0/download/postgres/move";
const MINUTE_MS: i64 = 60_000;
const DAY_MS: i64 = 24 * 60 * MINUTE_MS;
const MIDNIGHT: i64 = 20_000 * DAY_MS;
const PAST_THE_DRAG_THRESHOLD: f32 = 12.0;

async fn with_downloads(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, cx| {
        seed(app);
        app.navigate(Route::Downloads, cx);
    });
    (app, core)
}

fn open(
    cx: &mut TestAppContext,
    app: Entity<AppModel>,
) -> (Entity<DownloadsView>, &mut VisualTestContext) {
    show_in_window(cx, |window, cx| DownloadsView::new(app, window, cx))
}

async fn open_an_hour_before_midnight(
    cx: &mut TestAppContext
) -> (Entity<DownloadsView>, Rc<Cell<i64>>, &mut VisualTestContext) {
    let (app, _) = with_downloads(cx).await;
    let now = Rc::new(Cell::new(MIDNIGHT - 60 * MINUTE_MS));
    let told = now.clone();
    let clock = Rc::new(move || Clock {
        now_ms: told.get(),
        has_24_hours: false,
        offset_ms: |_| 0,
    });
    let by_the_clock = |window: &mut Window, cx: &mut Context<DownloadsView>| {
        DownloadsView::by_the_clock(app, clock, window, cx)
    };
    let (view, window) = show_in_window(cx, by_the_clock);
    (view, now, window)
}

fn route(
    app: &Entity<AppModel>,
    window: &VisualTestContext,
) -> Route {
    app.read_with(window, |app, _| app.route().clone())
}

fn center(
    window: &mut VisualTestContext,
    card: &'static str,
) -> Point<Pixels> {
    window.debug_bounds(card).expect(card).center()
}

fn carry(
    window: &mut VisualTestContext,
    card: &'static str,
    to: Point<Pixels>,
) {
    let from = center(window, card);
    let left = Some(MouseButton::Left);
    let lifted = from + point(px(PAST_THE_DRAG_THRESHOLD), px(0.0));
    window.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_move(lifted, left, Modifiers::none());
    window.simulate_mouse_move(to, left, Modifiers::none());
    window.run_until_parked();
}

#[gpui::test]
async fn each_button_asks_core_and_the_card_waits_for_the_answer(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx).await;
    let (view, window) = open(cx, app);
    for (tile, button, method, path) in [
        (
            None,
            "downloads.pause",
            Method::Post,
            "/v0/download/caddy/pause",
        ),
        (
            None,
            "downloads.cancel",
            Method::Delete,
            "/v0/download/caddy",
        ),
        (
            Some("downloads.tile.minecraft"),
            "downloads.now.github.com/rabbyte/minecraft",
            Method::Post,
            "/v0/download/minecraft/move",
        ),
        (
            Some("downloads.tile.minecraft"),
            "downloads.cancel.github.com/rabbyte/minecraft",
            Method::Delete,
            "/v0/download/minecraft",
        ),
        (None, "downloads.clear", Method::Delete, "/v0/download"),
    ] {
        core.route_status(method, path, ACCEPTED, None);
        if let Some(tile) = tile {
            point_at(window, tile);
        }
        click(window, button);
        core.wait_call(method, path).await;
        let waits = view.read_with(window, |view, _| {
            let mut waiting = view.page.waiting.iter();
            waiting.any(|card| card.job_id == "minecraft")
        });
        assert!(waits, "{button}");
    }
}

#[gpui::test]
async fn a_paused_download_is_resumed(cx: &mut TestAppContext) {
    const RESUME: &str = "/v0/download/caddy/resume";
    let (app, core) = with_downloads(cx).await;
    core.route_status(Method::Post, RESUME, ACCEPTED, None);
    app.read_with(cx, |app, _| {
        let downloads = &app.services.downloads;
        let queue = downloads.of(LOCAL_CONNECTION_ID).queue;
        let paused = DownloadQueue {
            paused: true,
            ..queue
        };
        downloads.set_queue(LOCAL_CONNECTION_ID, paused);
    });
    let (_, window) = open(cx, app);
    click(window, "downloads.resume");
    core.wait_call(Method::Post, RESUME).await;
}

#[gpui::test]
async fn the_keyboard_on_cancel_is_not_on_the_cancel_of_the_next_job(cx: &mut TestAppContext) {
    const PLACE_OF_CANCEL: usize = 2;
    const CANCEL: &str = "/v0/download/caddy";
    const START_THE_NEXT: &str = "/v0/download/minecraft/move";
    let (app, core) = with_downloads(cx).await;
    core.route_status(Method::Delete, CANCEL, ACCEPTED, None);
    core.route_status(Method::Post, START_THE_NEXT, ACCEPTED, None);
    let shown = app.clone();
    let (_, window) = open(cx, shown);
    window.update(|window, _| window.activate_window());
    (0..PLACE_OF_CANCEL).for_each(|_| window.update(|window, _| window.focus_next()));
    window.run_until_parked();
    let on_cancel = window.update(|window, cx| window.focused(cx));
    press_key(window, "enter");
    core.wait_call(Method::Delete, CANCEL).await;
    app.read_with(window, |app, _| {
        let downloads = &app.services.downloads;
        let mut queue = downloads.of(LOCAL_CONNECTION_ID).queue;
        queue.jobs.retain(|job| job.id == "minecraft");
        queue.jobs[0].stage = DownloadStage::Downloading;
        downloads.set_queue(LOCAL_CONNECTION_ID, queue);
    });
    window.run_until_parked();
    let left_on = window.update(|window, cx| window.focused(cx));
    assert!(left_on.is_some() && left_on != on_cancel);
    window.update(|window, _| window.focus_next());
    window.run_until_parked();
    press_key(window, "enter");
    core.wait_call(Method::Post, START_THE_NEXT).await;
}

async fn with_a_failed_update(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = with_downloads(cx).await;
    let failed = DownloadJob {
        id: "game".into(),
        namespace: GAME.into(),
        verb: DownloadVerb::Update,
        stage: DownloadStage::Failed,
        failure: Some(DownloadFailure::default()),
        ..DownloadJob::default()
    };
    app.read_with(cx, |app, _| {
        let queue = DownloadQueue {
            paused: false,
            jobs: vec![failed],
        };
        app.services.downloads.set_queue(LOCAL_CONNECTION_ID, queue);
    });
    (app, core)
}

#[gpui::test]
async fn a_failed_job_is_tried_again(cx: &mut TestAppContext) {
    const UPDATE: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/update";
    let (app, core) = with_a_failed_update(cx).await;
    let detail = json!({
        "namespace": GAME, "name": "Game", "description": "", "state": "outdated",
        "user_installed": true
    });
    let detail_path = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
    core.route(Method::Get, detail_path, detail);
    core.route_status(Method::Post, UPDATE, ACCEPTED, None);
    let (_, window) = open(cx, app);
    point_at(window, "downloads.tile.game");
    click(window, "downloads.again.game");
    core.wait_call(Method::Post, UPDATE).await;
}

#[gpui::test]
async fn a_card_opens_the_version_its_job_names(cx: &mut TestAppContext) {
    let (app, _core) = with_a_failed_update(cx).await;
    let shown = app.clone();
    let (_, window) = open(cx, shown);
    click(window, "downloads.tile.game");
    assert_eq!(route(&app, window), Route::arrow(GAME));
}

#[gpui::test]
async fn the_place_of_the_large_card_belongs_to_its_arrow(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx).await;
    let shown = app.clone();
    let (view, window) = open(cx, shown);
    let current = view.read_with(window, |view, _| view.page.current.clone());
    let place = format!("downloads.current:{}", current.expect("a job").namespace);
    click(window, "downloads.current.banner");
    app.read_with(window, |app, _| {
        assert!(app.flight.place_of(&place).is_some());
        let opened = app.opened_card().map(|card| card.place.clone());
        assert_eq!(opened, Some(place.into()));
    });
}

#[gpui::test]
async fn the_cards_of_both_grids_have_the_menu_of_their_arrow(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx).await;
    cx.update(|cx| install_menu(cx, PicksFromTheMenu("Open")));
    let shown = app.clone();
    let (_, window) = open(cx, shown);
    for (card, arrow) in [
        ("downloads.tile.minecraft", "github.com/rabbyte/minecraft"),
        ("downloads.tile.valheim", "github.com/rabbyte/valheim"),
    ] {
        right_click(window, card);
        assert_eq!(route(&app, window), Route::arrow(arrow), "{card}");
    }
}

#[gpui::test]
async fn the_page_is_drawn_again_when_the_day_changes(cx: &mut TestAppContext) {
    let (view, now, window) = open_an_hour_before_midnight(cx).await;
    let drawn = Rc::new(Cell::new(0));
    let counted = drawn.clone();
    let _watching =
        window.update(|_, cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
    let next_day = MIDNIGHT + DAY_MS;
    for (minutes, at, times) in [
        (59, MIDNIGHT - MINUTE_MS, 0),
        (1, MIDNIGHT, 1),
        (24 * 60 - 1, next_day - MINUTE_MS, 1),
        (1, next_day, 2),
    ] {
        now.set(at);
        let passed = Duration::from_secs(minutes * 60);
        window.executor().advance_clock(passed);
        window.run_until_parked();
        assert_eq!(drawn.get(), times, "{at}");
    }
    assert_eq!(
        view.read_with(window, |view, _| view.clock.now_ms),
        next_day
    );
}

#[gpui::test]
async fn the_time_is_asked_again_when_the_window_becomes_active(cx: &mut TestAppContext) {
    let (view, now, window) = open_an_hour_before_midnight(cx).await;
    let after_a_sleep = MIDNIGHT + DAY_MS;
    window.deactivate_window();
    now.set(after_a_sleep);
    let told = |window: &mut VisualTestContext| view.read_with(window, |view, _| view.clock.now_ms);
    assert!(told(window) < MIDNIGHT);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    assert_eq!(told(window), after_a_sleep);
}

#[gpui::test]
async fn a_card_dropped_beside_another_takes_its_place_in_the_queue(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx).await;
    core.route_status(Method::Post, MOVE_POSTGRES, ACCEPTED, None);
    let (view, window) = open(cx, app);
    let other = window.debug_bounds("downloads.tile.minecraft").unwrap();
    let left_half = point(other.left() + px(PAST_THE_DRAG_THRESHOLD), other.center().y);
    carry(window, "downloads.tile.postgres", left_half);
    let over = view.read_with(window, |view, _| view.over.clone());
    assert_eq!(over, Some(DropTarget::Before("minecraft".into())));
    window.simulate_mouse_up(left_half, MouseButton::Left, Modifiers::none());
    core.wait_call(Method::Post, MOVE_POSTGRES).await;
    let sent = core
        .calls()
        .into_iter()
        .find(|call| call.path == MOVE_POSTGRES);
    assert_eq!(sent.unwrap().body, Some(json!({"position": 1})));
}

#[gpui::test]
async fn a_card_over_the_large_one_would_be_downloaded_now_and_over_itself_stays(
    cx: &mut TestAppContext
) {
    let (app, _) = with_downloads(cx).await;
    let (view, window) = open(cx, app);
    let large = center(window, "downloads.current");
    let itself = center(window, "downloads.tile.postgres");
    for (at, expected) in [(large, Some(DropTarget::Now)), (itself, None)] {
        carry(window, "downloads.tile.postgres", at);
        let over = view.read_with(window, |view, _| view.over.clone());
        assert_eq!(over, expected);
        window.simulate_mouse_up(itself, MouseButton::Left, Modifiers::none());
    }
}

#[gpui::test]
async fn a_refused_request_is_told(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx).await;
    core.route_fn(Method::Post, "/v0/download/caddy/pause", |_| async {
        Err(ApiError::new("its steps have started", 422))
    });
    let shown = app.clone();
    let (_, window) = open(cx, shown);
    click(window, "downloads.pause");
    wait_for(&app, window, |app| {
        app.toast()
            .is_some_and(|(_, said)| said.contains("its steps have started"))
    })
    .await;
}

#[gpui::test]
async fn a_card_and_the_large_banner_open_their_arrow(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx).await;
    let shown = app.clone();
    let (_, window) = open(cx, shown);
    for (pressed, arrow) in [
        ("downloads.current.banner", "github.com/rabbyte/caddy"),
        ("downloads.tile.minecraft", "github.com/rabbyte/minecraft"),
        ("downloads.tile.valheim", "github.com/rabbyte/valheim"),
    ] {
        click(window, pressed);
        assert_eq!(route(&app, window), Route::arrow(arrow), "{pressed}");
    }
}

#[gpui::test]
async fn the_page_takes_the_colours_of_the_download_at_the_front(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx).await;
    let shown = app.clone();
    let (_, window) = open(cx, shown);
    let art = app.read_with(window, |app, _| app.named_art());
    let Some(NamedArt::Shown(art)) = art else {
        panic!("the page names no art");
    };
    assert_eq!(art.namespace, "github.com/rabbyte/caddy");
}

#[gpui::test]
async fn a_queue_with_nothing_in_it_says_so(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx).await;
    app.read_with(cx, |app, _| {
        let nothing = DownloadQueue::default();
        app.services
            .downloads
            .set_queue(LOCAL_CONNECTION_ID, nothing);
    });
    let (view, window) = open(cx, app);
    assert!(view.read_with(window, |view, _| view.page.is_empty()));
    assert!(!is_shown(window, "downloads.current"));
    assert!(!is_shown(window, "downloads.clear"));
}

#[gpui::test]
async fn a_host_without_downloads_leads_to_discover(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx).await;
    let host = app.read_with(cx, |app, _| app.services.host.clone());
    let unknown = async { Err::<(), _>(ApiError::new("404 page not found", 404).into()) };
    host.ask(NewRoute::Downloads, unknown).await.unwrap_err();
    let shown = app.clone();
    let (_, window) = open(cx, shown);
    assert_eq!(route(&app, window), Route::Home);
}

#[gpui::test]
async fn nothing_moves_when_a_job_waits_for_an_app_and_goes_on(cx: &mut TestAppContext) {
    let mut before = None;
    for waiting_for in [None, Some(GAME.to_owned()), None] {
        let (app, _) = core_app(cx).await;
        let job = |id: &str| DownloadJob {
            id: id.into(),
            namespace: GAME.into(),
            stage: DownloadStage::Installing,
            total: Some(1),
            received: 1,
            waiting_for: waiting_for.clone(),
            ..DownloadJob::default()
        };
        let queue = DownloadQueue {
            jobs: vec![job("now"), job("then")],
            ..DownloadQueue::default()
        };
        app.read_with(cx, |app, _| {
            let downloads = &app.services.downloads;
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        });
        let (_, window) = open(cx, app);
        window.run_until_parked();
        let places = [
            "downloads.current",
            "downloads.progress",
            "downloads.tile.then",
        ]
        .map(|part| window.debug_bounds(part).expect(part));
        assert_eq!(*before.get_or_insert(places), places);
    }
}

const TWO_LINES: f32 = 33.0;

fn waits_for(
    id: &str,
    app: &str,
) -> DownloadJob {
    DownloadJob {
        id: id.into(),
        namespace: GAME.into(),
        stage: DownloadStage::Installing,
        total: Some(1),
        received: 1,
        waiting_for: Some(format!("github.com/acme/{app}")),
        ..DownloadJob::default()
    }
}

async fn open_with_jobs(
    jobs: Vec<DownloadJob>,
    cx: &mut TestAppContext,
) -> &mut VisualTestContext {
    let (app, _) = core_app(cx).await;
    let queue = DownloadQueue {
        jobs,
        ..DownloadQueue::default()
    };
    app.read_with(cx, |app, _| {
        let downloads = &app.services.downloads;
        downloads.set_queue(LOCAL_CONNECTION_ID, queue);
    });
    open(cx, app).1
}

#[gpui::test]
async fn a_wait_under_a_queued_card_keeps_its_end_for_an_app_with_a_long_name(
    cx: &mut TestAppContext
) {
    let long = "a-very-long-name".repeat(16);
    for width in [1200.0, 800.0] {
        let jobs = vec![waits_for("now", &long), waits_for("then", &long)];
        let window = open_with_jobs(jobs, cx).await;
        window.simulate_resize(size(px(width), px(900.0)));
        window.run_until_parked();
        let card = window.debug_bounds("downloads.tile.then").unwrap();
        let painted = (1..long.len()).rev().find_map(|kept| {
            let sentence = format!("Waiting for {}… to close", &long[..kept]);
            let bounds = window.debug_bounds(sentence.leak());
            bounds.filter(|bounds| bounds.size.width == card.size.width)
        });
        let painted = painted.unwrap_or_else(|| panic!("{width}: the end is lost"));
        assert!(painted.size.height <= px(TWO_LINES), "{width}: {painted:?}");
        assert_eq!(painted.right(), card.right(), "{width}");
    }
}

#[gpui::test]
async fn a_wait_for_an_app_with_a_long_name_stays_in_the_bar(cx: &mut TestAppContext) {
    let long = "a-very-long-name".repeat(16);
    let window = open_with_jobs(vec![waits_for("now", &long)], cx).await;
    for width in [1200.0, 800.0] {
        window.simulate_resize(size(px(width), px(900.0)));
        window.run_until_parked();
        let [bar, sentence] = ["downloads.progress", "dot-bar-sentence"]
            .map(|part| window.debug_bounds(part).expect(part));
        assert!(sentence.size.width > px(0.0));
        assert_eq!(sentence.right(), bar.right() - px(16.0), "{width}");
    }
}
