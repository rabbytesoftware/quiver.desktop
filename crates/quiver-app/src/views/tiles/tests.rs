mod badges;
mod keeps_the_menu;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    div, point, px, Context, Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext,
    Window,
};
use quiver_state::core_api::Method;
use quiver_state::domain::{
    ActiveRun, ArrowEntry, ArrowState, ArrowSurface, ConnectionStatus, DownloadJob, DownloadQueue,
    Extends, RuntimeUpdate, SurfaceMode, LOCAL_CONNECTION_ID,
};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::tile::{BadgePolicy, Marks};
use quiver_ui::{install_menu, MenuLine, MenuPlace};
use serde_json::json;

use self::keeps_the_menu::KeepsTheMenu;
use super::*;
use crate::model::ArrowDialog;
use crate::views::arrow_page::testing::serve;
use crate::views::consent::CONSENT_MODAL;
use crate::views::menus::testing::MenuInHand;
use crate::views::showing::{click, is_shown, point_at, right_click, show, PicksFromTheMenu};
use crate::views::starting::testing::{
    core_app, press_key, run_step, targets_with, wait_for, GAME, STOP_GAME,
};

const WIDTH: f32 = 300.0;
const CARD: &str = "page.tile.github.com/acme/game@stable";
const RISE: Duration = Duration::from_millis(40);
const PAST_THE_DRAG_THRESHOLD: f32 = 12.0;
const GAME_DETAIL: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
const GAME_1_4: &str = "/v0/arrow/github.com%2Facme%2Fgame%401.4.0/manifest";

struct OneCard {
    app: Entity<AppModel>,
    card: TileInput,
}

impl Render for OneCard {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let card = tile("page", self.card.clone(), WIDTH, &self.app, cx);
        div().p(px(50.0)).child(card)
    }
}

fn game(state: ArrowState) -> TileInput {
    TileInput {
        state: Some(state),
        policy: BadgePolicy::WithLibraryState,
        user_installed: true,
        can_start: true,
        ..TileInput::arrow(GAME, "Game")
    }
}

fn press_its_button(window: &mut VisualTestContext) {
    point_at(window, &format!("page.tile.{GAME}"));
    click(window, "tile.github.com/acme/game.start");
}

#[gpui::test]
async fn the_button_of_a_lost_arrow_stops_the_version_on_the_card(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    let card = game(ArrowState::Detached);
    let (_, window) = show(cx, |_| OneCard { app, card });
    press_its_button(window);
    core.wait_call(Method::Post, STOP_GAME).await;
}

#[gpui::test]
async fn a_start_from_a_card_asks_for_consent_like_any_other(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let (shown, card) = (app.clone(), game(ArrowState::Ready));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    press_its_button(window);
    wait_for(&app, window, |app| app.modals.is_open(CONSENT_MODAL)).await;
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::Home, "the button does not open the page too");
}

fn shows_its_interface(app: &AppModel) {
    let services = &app.services;
    services.status.set_status(ConnectionStatus::Ready);
    services.arrows.set_catalog(&[ArrowCatalogRecord {
        namespace: GAME.into(),
        ..ArrowCatalogRecord::default()
    }]);
    let surface = ArrowSurface {
        mode: SurfaceMode::Listen,
        path: "/".into(),
        ready: true,
    };
    services.arrows.apply_runtime_update(RuntimeUpdate {
        namespace: GAME.into(),
        state: ArrowState::Running,
        active_run: Some(ActiveRun {
            surface: Some(surface),
            ..ActiveRun::default()
        }),
        ..RuntimeUpdate::default()
    });
}

#[gpui::test]
async fn open_on_a_card_asks_for_the_arrows_own_window(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    app.read_with(cx, |app, _| shows_its_interface(app));
    let row = app.read_with(cx, |app, _| app.services.arrows.entry(GAME));
    let (shown, card) = (app.clone(), TileInput::from_arrow_entry(&row.unwrap()));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    press_its_button(window);
    app.read_with(window, |app, _| {
        assert!(app.hosting.holds(LOCAL_CONNECTION_ID, GAME));
        assert_eq!(app.route(), &Route::Home);
    });
}

#[gpui::test]
async fn a_card_opens_the_page_of_its_arrow(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let (shown, card) = (app.clone(), game(ArrowState::Ready));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    click(window, &format!("page.tile.{GAME}"));
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::arrow("github.com/acme/game"));
}

#[gpui::test]
async fn a_card_keeps_its_place_when_its_arrow_is_installed(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let found = TileInput::arrow("github.com/acme/game", "Game");
    let places = [found, game(ArrowState::Ready)].map(|card| {
        let shown = app.clone();
        app.update(cx, |app, cx| app.navigate(Route::Home, cx));
        let (_, window) = show(cx, |_| OneCard {
            app: shown,
            card: card.clone(),
        });
        click(window, &format!("page.tile.{}", card.namespace));
        app.read_with(window, |app, _| {
            let opened = app.opened_card();
            opened.map(|opened| opened.place.clone())
        })
    });
    assert_eq!(
        places,
        [(); 2].map(|()| Some("page.tile.github.com/acme/game".into()))
    );
}

#[gpui::test]
async fn a_card_of_the_library_opens_the_version_it_has(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let row = ArrowEntry {
        namespace: GAME.into(),
        name: "Game".into(),
        ..ArrowEntry::default()
    };
    let (shown, card) = (app.clone(), TileInput::from_arrow_entry(&row));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    click(window, CARD);
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::arrow(GAME));
}

#[gpui::test]
async fn a_carried_card_is_lifted_until_it_is_dropped(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let (shown, card) = (app.clone(), game(ArrowState::Ready));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    let host = app.read_with(window, |app, _| app.services.host.id());
    let is_lifted = |window: &mut VisualTestContext| {
        window.update(|_, cx| CarriedArrow::is_lifted(&host, GAME, cx))
    };
    let from = window.debug_bounds(CARD).expect("the card").center();
    let to = from + point(px(PAST_THE_DRAG_THRESHOLD), px(0.0));
    window.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    window.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    assert!(is_lifted(window));
    window.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert!(!is_lifted(window));
}

#[gpui::test]
async fn a_pick_in_the_menu_of_a_card_is_carried_out(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, core) = core_app(cx).await;
    let detail = json!({
        "namespace": GAME, "name": "Game", "description": "", "state": "running",
        "user_installed": true
    });
    core.route(Method::Get, GAME_DETAIL, detail);
    let (shown, card) = (app.clone(), game(ArrowState::Running));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    right_click(window, CARD);
    menu.opened().await;
    menu.pick("Open", window);
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::arrow("github.com/acme/game"));
    right_click(window, CARD);
    menu.opened().await;
    menu.pick("Stop", window);
    core.wait_call(Method::Post, STOP_GAME).await;
}

#[gpui::test]
async fn the_menu_of_the_focused_card_opens_at_the_card_with_the_keyboard(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, core) = core_app(cx).await;
    core.route_error(Method::Get, GAME_DETAIL, 404, "gone");
    let (_, window) = show(cx, |_| OneCard {
        app: app.clone(),
        card: game(ArrowState::Running),
    });
    window.update(|window, _| window.focus_next());
    let at_the_card = MenuPlace::Under(window.debug_bounds(CARD).expect("the card"));
    for keys in ["shift-f10", "menu"] {
        press_key(window, keys);
        menu.opened().await;
        assert_eq!(menu.place(), at_the_card, "{keys}");
        menu.pick("Open", window);
        let route = app.update(window, |app, cx| {
            let opened = app.route().clone();
            app.navigate(Route::Home, cx);
            opened
        });
        assert_eq!(route, Route::arrow("github.com/acme/game"), "{keys}");
    }
}

#[gpui::test]
async fn settings_and_inspect_open_right_away_from_a_card(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, core) = core_app(cx).await;
    serve(&core, GAME, json!({}));
    let (shown, card) = (app.clone(), game(ArrowState::Ready));
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    for (label, dialog) in [
        ("Settings…", ArrowDialog::Settings),
        ("Inspect…", ArrowDialog::Inspect),
    ] {
        app.update(window, |app, cx| app.navigate(Route::Home, cx));
        right_click(window, CARD);
        menu.opened().await;
        menu.pick(label, window);
        app.update(window, |app, _| {
            assert_eq!(app.route(), &Route::arrow(GAME));
            assert_eq!(app.take_dialog(GAME), Some(dialog));
        });
    }
}

#[gpui::test]
async fn a_method_of_the_arrow_runs_from_the_menu_of_its_card(cx: &mut TestAppContext) {
    const BACKUP: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/backup";
    let (app, core) = core_app(cx).await;
    let detail = json!({
        "namespace": GAME, "name": "Game", "description": "", "state": "ready",
        "user_installed": true
    });
    let methods = json!({
        "backup": {"available_in": ["ready"], "steps": [run_step("save")]}
    });
    let manifest = json!({
        "namespace": "github.com/acme/game", "name": "Game", "tags": null, "variables": [],
        "targets": targets_with(json!({}), methods), "manifest": {}
    });
    core.route(Method::Get, GAME_DETAIL, detail);
    core.route(Method::Get, &format!("{GAME_DETAIL}/manifest"), manifest);
    core.route_status(Method::Post, BACKUP, 202, None);
    cx.update(|cx| install_menu(cx, PicksFromTheMenu("backup")));
    let card = game(ArrowState::Ready);
    let (_, window) = show(cx, |_| OneCard { app, card });
    right_click(window, CARD);
    core.wait_call(Method::Post, BACKUP).await;
}

#[gpui::test]
async fn a_card_whose_arrow_is_in_the_queue_does_not_offer_it_again(cx: &mut TestAppContext) {
    const FOUND: &str = "page.tile.github.com/acme/game";
    const GET: &str = "tile.github.com/acme/game.start";
    let (app, _core) = core_app(cx).await;
    let lines = Rc::new(RefCell::new(Vec::new()));
    let kept = KeepsTheMenu(lines.clone());
    cx.update(|cx| install_menu(cx, kept));
    let card = TileInput {
        state: Some(ArrowState::Absent),
        policy: BadgePolicy::WithLibraryState,
        ..TileInput::arrow("github.com/acme/game", "Game")
    };
    let queue = DownloadQueue {
        paused: false,
        jobs: vec![DownloadJob {
            namespace: GAME.into(),
            ..DownloadJob::default()
        }],
    };
    let set_queue = |cx: &TestAppContext, queue| {
        app.read_with(cx, |app, _| {
            app.services.downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        });
    };
    set_queue(cx, queue);
    let shown = app.clone();
    let (view, window) = show(cx, |_| OneCard { app: shown, card });
    point_at(window, FOUND);
    assert!(!is_shown(window, GET));
    right_click(window, FOUND);
    assert_eq!(*lines.borrow(), [MenuLine::item("Open")]);
    set_queue(window, DownloadQueue::default());
    right_click(window, FOUND);
    assert!(lines.borrow().contains(&MenuLine::item("Install")));
    view.update(window, |_, cx| cx.notify());
    window.run_until_parked();
    assert!(is_shown(window, GET));
}

#[gpui::test]
async fn the_badge_of_an_extension_opens_the_app_it_extends(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let extends = Extends {
        namespace: GAME.into(),
        ..Extends::default()
    };
    let card = TileInput {
        marks: Marks {
            extends: Some(extends),
            ..Marks::default()
        },
        ..TileInput::arrow("github.com/acme/map", "Map")
    };
    let shown = app.clone();
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    point_at(window, "page.tile.github.com/acme/map");
    window.executor().advance_clock(RISE);
    window.update(|window, _| window.refresh());
    window.run_until_parked();
    click(window, "page.tile.github.com/acme/map-parent");
    let route = app.read_with(window, |app, _| app.route().clone());
    assert_eq!(route, Route::arrow("github.com/acme/game"));
}

#[gpui::test]
async fn get_asks_for_the_version_the_card_shows(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    let card = TileInput {
        version: "1.4.0".into(),
        state: Some(ArrowState::Absent),
        policy: BadgePolicy::WithLibraryState,
        ..TileInput::arrow("github.com/acme/game", "Game")
    };
    let shown = app.clone();
    let (_, window) = show(cx, |_| OneCard { app: shown, card });
    point_at(window, "page.tile.github.com/acme/game");
    click(window, "tile.github.com/acme/game.start");
    core.wait_call(Method::Get, GAME_1_4).await;
}

#[gpui::test]
async fn a_card_that_comes_under_a_still_pointer_waits_for_it_to_move(cx: &mut TestAppContext) {
    const BUTTON: &str = "tile.github.com/acme/game.start";
    let (app, _core) = core_app(cx).await;
    let (_, window) = show(cx, |_| gpui::Empty);
    let at = point(px(200.0), px(120.0));
    window.simulate_mouse_move(at, None, Modifiers::none());
    let card = game(ArrowState::Ready);
    window.update(|window, cx| window.replace_root(cx, |_, _| OneCard { app, card }));
    window.run_until_parked();
    assert!(window.debug_bounds(CARD).expect("the card").contains(&at));
    assert!(window.debug_bounds(BUTTON).is_none());
    window.simulate_mouse_move(at + point(px(1.0), px(0.0)), None, Modifiers::none());
    window.run_until_parked();
    assert!(window.debug_bounds(BUTTON).is_some());
}
