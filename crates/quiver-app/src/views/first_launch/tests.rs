use std::time::Duration;

use gpui::{
    point, px, size, AssetSource as _, Entity, Modifiers, MouseButton, TestAppContext,
    VisualTestContext,
};
use quiver_state::domain::ConnectionStatus;
use quiver_state::first_launch::{
    CardPointer, DataFolder, FirstLaunch, QUIVER_BANNER, QUIVER_ICON,
};
use quiver_state::settings::RemoteControl;
use quiver_theme::Mode;

use crate::demo::testing::demo_app;
use crate::model::{AppModel, Route};
use crate::shell::AppShell;
use crate::views::menus::testing::{right_click, MenuInHand};
use crate::window::testing::{rooted, wear};

const CARD: &str = "first-launch.tile.github.com/rabbytesoftware/quiver.desktop";
const GET: &str = "tile.github.com/rabbytesoftware/quiver.desktop.start";
const QUIVER: &str = "github.com/rabbytesoftware/quiver.desktop";
const INSTALL: &str = "arrow.action.install";
const CONTROLS: [&str; 8] = [
    "sidebar.toggle",
    "sidebar.back",
    "sidebar.forward",
    "sidebar.search",
    "sidebar.mode.library",
    "sidebar.mode.downloads",
    "sidebar.settings",
    "sidebar.build",
];
const MOST_TAB_STOPS: usize = 40;

async fn open(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let (app, _, cx) = open_shell(cx).await;
    (app, cx)
}

async fn open_shell(
    cx: &mut TestAppContext
) -> (Entity<AppModel>, Entity<AppShell>, &mut VisualTestContext) {
    let app = demo_app(cx).await;
    cx.update(|cx| wear(cx, Mode::Light));
    app.update(cx, |app, _| app.begin_first_launch());
    let model = app.clone();
    let (shell, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.0), px(800.0)));
    cx.run_until_parked();
    (app, shell, cx)
}

fn point_at(
    selector: &'static str,
    cx: &mut VisualTestContext,
) {
    let at = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
}

fn press(
    selector: &'static str,
    cx: &mut VisualTestContext,
) {
    let at = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn now(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> (FirstLaunch, Route) {
    app.read_with(cx, |app, _| (app.first_launch, app.route().clone()))
}

fn is_discover_with_nothing_behind(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) {
    app.read_with(cx, |app, _| {
        let kept = FirstLaunch::load(app.services.key_value.as_ref(), DataFolder::InUse);
        assert_eq!(
            (app.first_launch, kept),
            (FirstLaunch::Over, FirstLaunch::Over)
        );
        assert_eq!(app.route(), &Route::Home);
        assert_eq!(
            (app.history.previous(), app.history.can_go_forward()),
            (None, false)
        );
        assert_eq!(app.toast(), None);
    });
}

#[gpui::test]
async fn the_card_stands_in_the_middle_of_the_page(cx: &mut TestAppContext) {
    let (_, cx) = open(cx).await;
    let page = cx.debug_bounds("first-launch").unwrap();
    let card = cx.debug_bounds(CARD).unwrap();
    assert_eq!(card.size.width, px(326.0));
    assert_eq!(card.center(), page.center());
}

#[gpui::test]
async fn get_leads_to_discover_at_once(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    point_at(CARD, cx);
    press(GET, cx);
    is_discover_with_nothing_behind(&app, cx);
}

#[gpui::test]
async fn the_menu_of_the_card_opens_and_installs(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, cx) = open(cx).await;
    let on_the_card = cx.debug_bounds(CARD).unwrap().center();
    let ask = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_down(on_the_card, MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
    };
    ask(cx);
    assert_eq!(menu.labels(), ["Open", "Install"]);
    menu.pick("Open", cx);
    assert_eq!(now(&app, cx), (FirstLaunch::Waiting, Route::arrow(QUIVER)));
    app.update(cx, |app, cx| app.back(cx));
    cx.run_until_parked();
    ask(cx);
    menu.pick("Install", cx);
    is_discover_with_nothing_behind(&app, cx);
}

#[gpui::test]
async fn only_a_drop_on_the_sidebar_installs(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let from = cx.debug_bounds(CARD).unwrap().center();
    let beside = from + point(px(200.0), px(200.0));
    for (to, expected) in [
        (beside, FirstLaunch::Waiting),
        (point(px(100.0), px(400.0)), FirstLaunch::Over),
    ] {
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(
            from + point(px(9.0), px(0.0)),
            MouseButton::Left,
            Modifiers::none(),
        );
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(now(&app, cx).0, expected);
    }
    is_discover_with_nothing_behind(&app, cx);
}

#[gpui::test]
async fn a_release_nobody_told_of_puts_the_card_back(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let from = cx.debug_bounds(CARD).unwrap().center();
    let in_the_sidebar = point(px(100.0), px(400.0));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for to in [from + point(px(9.0), px(0.0)), in_the_sidebar] {
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    }
    cx.simulate_mouse_move(in_the_sidebar, None, Modifiers::none());
    assert!(!cx.update(|_, cx| cx.has_active_drag()));
    cx.simulate_click(in_the_sidebar, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(now(&app, cx).0, FirstLaunch::Waiting);
}

#[gpui::test]
async fn the_hosts_button_rests_like_the_others(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, cx) = open(cx).await;
    app.update(cx, |app, cx| {
        app.remote_control = RemoteControl::On;
        cx.notify();
    });
    cx.run_until_parked();
    press("sidebar.hosts", cx);
    right_click("sidebar.hosts", cx);
    app.read_with(cx, |app, _| assert!(!app.overview.is_open()));
    assert_eq!(menu.labels(), Vec::<String>::new());
}

#[gpui::test]
async fn another_theme_and_a_new_window_leave_the_install_running(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    press(CARD, cx);
    press(INSTALL, cx);
    cx.update(|_, cx| wear(cx, Mode::Dark));
    cx.run_until_parked();
    let model = app.clone();
    let (_, again) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
    again.run_until_parked();
    let begun = FirstLaunch::Installing { steps_done: 0 };
    assert_eq!(now(&app, again), (begun, Route::arrow(QUIVER)));
    let mut stage = begun;
    while let Some(wait) = stage.next_change_in() {
        again.executor().advance_clock(wait);
        again.run_until_parked();
        stage = stage.after_change();
        assert_eq!(now(&app, again).0, stage);
    }
    is_discover_with_nothing_behind(&app, again);
}

#[gpui::test]
async fn the_edge_of_the_sidebar_stands_still(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let before = app.read_with(cx, |app, _| app.shell);
    let edge = cx.debug_bounds("sidebar.resize").unwrap().center();
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
    for x in [200.0, 40.0] {
        cx.simulate_mouse_move(point(px(x), edge.y), MouseButton::Left, Modifiers::none());
    }
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
    for _ in 0..MOST_TAB_STOPS {
        cx.update(|window, _| window.focus_next());
        cx.simulate_keystrokes("home");
    }
    app.read_with(cx, |app, _| assert_eq!(app.shell, before));
}

#[gpui::test]
async fn install_on_the_page_takes_its_four_steps(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    press(CARD, cx);
    assert_eq!(now(&app, cx), (FirstLaunch::Waiting, Route::arrow(QUIVER)));
    app.read_with(cx, |app, _| {
        app.services
            .status
            .set_status(ConnectionStatus::Disconnected);
    });
    cx.run_until_parked();
    press(INSTALL, cx);
    for steps_done in 0..=4 {
        let installing = FirstLaunch::Installing { steps_done };
        assert_eq!(now(&app, cx), (installing, Route::arrow(QUIVER)));
        let wait = installing.next_change_in().unwrap();
        cx.executor().advance_clock(wait - Duration::from_millis(1));
        cx.run_until_parked();
        assert_eq!(now(&app, cx).0, installing, "not before its time");
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
    }
    is_discover_with_nothing_behind(&app, cx);
}

#[gpui::test]
async fn the_pointer_on_the_card_or_the_install_darkens_the_slot(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let pointer = |cx: &VisualTestContext| app.read_with(cx, |app, _| app.card_pointer);
    point_at(CARD, cx);
    assert_eq!(pointer(cx), CardPointer::OnCard);
    point_at("first-launch.slot", cx);
    assert_eq!(pointer(cx), CardPointer::Away);
    press(CARD, cx);
    point_at("sidebar.settings", cx);
    assert_eq!(pointer(cx), CardPointer::Away);
    point_at(INSTALL, cx);
    assert_eq!(pointer(cx), CardPointer::OnInstallButton);
}

#[gpui::test]
async fn no_control_of_the_sidebar_answers_until_it_is_over(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, cx) = open(cx).await;
    let shell = app.read_with(cx, |app, _| app.shell);
    let untouched = |app: &Entity<AppModel>, cx: &VisualTestContext| {
        assert_eq!(now(app, cx), (FirstLaunch::Waiting, Route::FirstLaunch));
        app.read_with(cx, |app, _| {
            assert_eq!((app.shell, app.console_open), (shell, false));
        });
    };
    for control in CONTROLS {
        press(control, cx);
        cx.simulate_keystrokes("a enter");
        untouched(&app, cx);
        right_click(control, cx);
    }
    right_click("first-launch.slot", cx);
    assert_eq!(menu.labels(), Vec::<String>::new());
    let settings = Route::Settings {
        tab: Default::default(),
    };
    app.update(cx, |app, cx| {
        app.navigate(settings.clone(), cx);
        app.toggle_console(cx);
    });
    untouched(&app, cx);
    press(CARD, cx);
    app.update(cx, |app, cx| app.back(cx));
    point_at(CARD, cx);
    press(GET, cx);
    press("sidebar.settings", cx);
    assert_eq!(now(&app, cx).1, settings);
}

#[gpui::test]
async fn the_keyboard_never_reaches_the_sidebar(cx: &mut TestAppContext) {
    let (app, shell, cx) = open_shell(cx).await;
    let is_reached = |cx: &mut VisualTestContext| {
        (0..MOST_TAB_STOPS).any(|_| {
            cx.update(|window, cx| {
                window.focus_next();
                let shell = shell.read(cx);
                shell.has_keyboard_in_the_sidebar(window, cx)
            })
        })
    };
    assert!(!is_reached(cx));
    point_at(CARD, cx);
    press(GET, cx);
    is_discover_with_nothing_behind(&app, cx);
    assert!(is_reached(cx), "all controls work then");
}

#[test]
fn quiver_s_own_pictures_are_in_the_app() {
    for picture in [QUIVER_BANNER, QUIVER_ICON] {
        let found = quiver_ui::assets().load(picture).unwrap();
        assert!(found.is_some(), "{picture}");
    }
}
