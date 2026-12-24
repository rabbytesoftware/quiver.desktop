use gpui::{point, px, Modifiers, MouseButton, Pixels, Point, TestAppContext, VisualTestContext};
use quiver_state::core_api::{ApiError, FakeCoreApi, Method};
use quiver_state::domain::{DownloadQueue, LOCAL_CONNECTION_ID};
use quiver_state::theme::NamedArt;
use serde_json::json;

use super::*;
use crate::demo::downloads::seed;
use crate::views::showing::{click, is_shown, point_at, show};
use crate::views::starting::testing::{core_app, wait_for};

const ACCEPTED: u16 = 202;
const MOVE_POSTGRES: &str = "/v0/download/postgres/move";
const PAST_THE_DRAG_THRESHOLD: f32 = 12.0;

fn with_downloads(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app(cx);
    app.update(cx, |app, cx| {
        seed(app);
        app.navigate(Route::Downloads, cx);
    });
    (app, core)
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
    let (app, core) = with_downloads(cx);
    let (_, window) = show(cx, |cx| DownloadsView::new(app, cx));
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
        core.route_status(method.clone(), path, ACCEPTED, None);
        if let Some(tile) = tile {
            point_at(window, tile);
        }
        click(window, button);
        core.wait_call(method, path).await;
        assert!(is_shown(window, "downloads.tile.minecraft"), "{button}");
    }
}

#[gpui::test]
async fn a_card_dropped_beside_another_takes_its_place_in_the_queue(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx);
    core.route_status(Method::Post, MOVE_POSTGRES, ACCEPTED, None);
    let (view, window) = show(cx, |cx| DownloadsView::new(app, cx));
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
fn a_card_over_the_large_one_would_be_downloaded_now_and_over_itself_stays(
    cx: &mut TestAppContext
) {
    let (app, _) = with_downloads(cx);
    let (view, window) = show(cx, |cx| DownloadsView::new(app, cx));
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
    let (app, core) = with_downloads(cx);
    core.route_fn(Method::Post, "/v0/download/caddy/pause", |_| async {
        Err(ApiError::new("its steps have started", 422))
    });
    let shown = app.clone();
    let (_, window) = show(cx, |cx| DownloadsView::new(shown, cx));
    click(window, "downloads.pause");
    wait_for(&app, window, |app| {
        app.toast()
            .is_some_and(|said| said.contains("its steps have started"))
    })
    .await;
}

#[gpui::test]
fn a_card_and_the_large_banner_open_their_arrow(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx);
    let shown = app.clone();
    let (_, window) = show(cx, |cx| DownloadsView::new(shown, cx));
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
fn the_page_takes_the_colours_of_the_download_at_the_front(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx);
    let shown = app.clone();
    let (_, window) = show(cx, |cx| DownloadsView::new(shown, cx));
    let art = app.read_with(window, |app, _| app.named_art());
    let Some(NamedArt::Shown(art)) = art else {
        panic!("the page names no art");
    };
    assert_eq!(art.namespace, "github.com/rabbyte/caddy");
}

#[gpui::test]
fn a_queue_with_nothing_in_it_says_so(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx);
    app.read_with(cx, |app, _| {
        let nothing = DownloadQueue::default();
        app.services
            .downloads
            .set_queue(LOCAL_CONNECTION_ID, nothing);
    });
    let (view, window) = show(cx, |cx| DownloadsView::new(app, cx));
    assert!(view.read_with(window, |view, _| view.page.is_empty()));
    assert!(!is_shown(window, "downloads.current"));
    assert!(!is_shown(window, "downloads.clear"));
}

#[gpui::test]
async fn a_host_without_downloads_leads_to_discover(cx: &mut TestAppContext) {
    let (app, _) = with_downloads(cx);
    let host = app.read_with(cx, |app, _| app.services.host.clone());
    let unknown = async { Err::<(), _>(ApiError::new("404 page not found", 404).into()) };
    host.ask(NewRoute::Downloads, unknown).await.unwrap_err();
    let shown = app.clone();
    let (_, window) = show(cx, |cx| DownloadsView::new(shown, cx));
    assert_eq!(route(&app, window), Route::Home);
}
