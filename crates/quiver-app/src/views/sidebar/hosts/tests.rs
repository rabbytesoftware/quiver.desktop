use std::cell::RefCell;
use std::future::pending;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    point, px, AppContext as _, Context, Entity, FocusHandle, Modifiers, MouseButton, ScrollDelta,
    ScrollWheelEvent, TestAppContext, TouchPhase, VisualTestContext,
};
use quiver_state::domain::local_connection;
use quiver_state::settings::preferences::save_build_indicator;
use quiver_state::settings::SettingsTab;
use quiver_state::shell::{SidebarPresence, SidebarSide};
use quiver_state::sidebar::OverviewEvent;
use quiver_ui::{CameFrom, WantedMotion};

use super::testing::{Opened, HEIGHT, HERE, LAB, OF_HERE, OF_LAB, OPENING};
use crate::model::{build_indicator, close_modal, AppModel, Route};
use crate::shell::testing::{place_around_the_window, tap};
use crate::views::menus::testing::{right_click, MenuInHand};
use crate::views::remote::testing::{app_with_lab, remote, NAS};
use crate::views::sidebar::{HostsRail, Sidebar};
use crate::views::starting::testing::{press, wait_for};
use crate::window::testing::rooted;
use crate::window::{WindowGrip, WindowPull};

const SIDEBAR: f32 = 294.0;
const HALFWAY: Duration = Duration::from_millis(100);
const FRAME: Duration = Duration::from_millis(16);
const SLIDE: Duration = Duration::from_millis(340);
const REST: Duration = Duration::from_millis(400);

fn turn_wheel(
    opened: &mut Opened<'_>,
    (right, down): (f32, f32),
    touch_phase: TouchPhase,
) {
    opened.cx.simulate_event(ScrollWheelEvent {
        position: point(px(150.0), px(HEIGHT / 2.0)),
        delta: ScrollDelta::Pixels(point(px(right), px(down))),
        touch_phase,
        ..ScrollWheelEvent::default()
    });
    opened.after(FRAME);
}

fn tab_of(
    opened: &Opened<'_>,
    host: &str,
) -> FocusHandle {
    opened.sidebar.read_with(opened.cx, |sidebar, _| {
        sidebar.hosts.tabs.of(host).cloned().unwrap()
    })
}

async fn rail_alone(
    cx: &mut TestAppContext,
    grip: WindowGrip,
) -> (Entity<AppModel>, Entity<Sidebar>, &mut VisualTestContext) {
    let (app, _) = app_with_lab(cx).await;
    cx.update(crate::menu::install);
    let slot: Rc<RefCell<Option<Entity<Sidebar>>>> = Rc::default();
    let (built, model) = (slot.clone(), app.clone());
    let (_, cx) = rooted(cx, move |window, cx| {
        let sidebar = cx.new(|cx| Sidebar::new(model.clone(), window, cx));
        built.replace(Some(sidebar.clone()));
        let mut rail = HostsRail::new(model, sidebar, cx);
        rail.grip = grip;
        rail
    });
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let sidebar = slot.take().unwrap();
    (app, sidebar, cx)
}

#[gpui::test]
async fn the_host_button_moves_the_window_aside_for_the_hosts(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    assert_eq!(opened.left("page"), 294.0);
    opened.open_overview();
    assert_eq!(opened.left("page"), 294.0 + 110.0);
    assert_eq!(opened.left("hosts.tab.lab"), 8.0);
    press(opened.cx, "sidebar.newFolder");
    let folders = opened.app.read_with(opened.cx, |app, _| {
        app.services
            .library
            .store()
            .read(|tree| tree.folders().count())
    });
    assert_eq!(folders, 2);
}

#[gpui::test]
async fn back_the_page_and_the_button_of_the_sidebar_close_the_overview(cx: &mut TestAppContext) {
    for closes in ["hosts.rail-back", "page", "sidebar.toggle"] {
        let mut opened = Opened::new(&mut *cx).await;
        opened.open_overview();
        press(opened.cx, closes);
        assert!(!opened.is_open(), "{closes}");
    }
}

#[gpui::test]
async fn on_the_right_the_hosts_come_in_from_the_right(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    opened.app.update(opened.cx, |app, cx| {
        app.put_sidebar_on(SidebarSide::Right, cx);
    });
    opened.open_overview();
    assert_eq!(opened.left("page"), -110.0);
    assert_eq!(opened.left("hosts.tab.lab"), 1200.0 - 110.0 + 8.0);
}

#[gpui::test]
async fn a_peeking_sidebar_stays_while_the_hosts_are_shown(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    opened.app.update(opened.cx, |app, cx| {
        app.shell.sidebar = SidebarPresence::Peeking;
        cx.notify();
    });
    opened.after(SLIDE);
    opened.after(SLIDE);
    opened.open_overview();
    let far_away = point(px(1000.0), px(300.0));
    opened
        .cx
        .simulate_mouse_move(far_away, None, Modifiers::none());
    let shell = opened.app.read_with(opened.cx, |app, _| app.shell);
    assert_eq!(shell.sidebar, SidebarPresence::Peeking);
}

#[gpui::test]
async fn add_host_goes_to_remote_control_and_asks_for_the_host(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    opened.open_overview();
    press(opened.cx, "hosts.add");
    assert!(!opened.is_open());
    let tab = SettingsTab::Remote;
    assert_eq!(opened.route(), Route::Settings { tab });
    assert!(opened.asks_for_a_host());
    opened.cx.update(|_, cx| close_modal(cx, "remote.adding"));
    opened.settled();
    opened.open_overview();
    press(opened.cx, "hosts.add");
    assert!(!opened.is_open(), "the page was there already");
    assert!(opened.asks_for_a_host());
}

#[gpui::test]
async fn moving_through_the_pages_and_a_sidebar_that_hides_close_the_overview(
    cx: &mut TestAppContext
) {
    type Act = fn(&mut AppModel, &mut Context<AppModel>);
    let acts: [(&str, Act); 4] = [
        ("back", AppModel::back),
        ("forward", AppModel::forward),
        ("hidden", AppModel::hide_sidebar),
        ("narrow", |app, cx| app.resize_sidebar(0.0, cx)),
    ];
    let opened = Opened::new(cx).await;
    opened.app.update(opened.cx, |app, cx| {
        app.navigate(Route::arrow("github.com/acme/app"), cx);
        for (name, act) in acts {
            app.turn_overview(OverviewEvent::PulledDown, cx);
            assert!(app.overview.is_open());
            act(app, cx);
            assert!(!app.overview.is_open(), "{name}");
        }
    });
}

#[gpui::test]
async fn escape_and_back_by_keyboard_return_to_the_host_button(cx: &mut TestAppContext) {
    for (reaches, closes) in [
        ("shift-tab", "enter"),
        ("shift-tab", "escape"),
        ("tab", "escape"),
    ] {
        let (app, sidebar, cx) = rail_alone(cx, WindowGrip::default()).await;
        app.update(cx, |app, cx| {
            app.turn_overview(OverviewEvent::PulledDown, cx);
        });
        tap(reaches, cx);
        tap(closes, cx);
        app.read_with(cx, |app, _| assert!(!app.overview.is_open(), "{closes}"));
        let has_focus = cx.update(|window, cx| sidebar.read(cx).hosts.button.is_focused(window));
        assert!(has_focus, "{closes} after {reaches}");
    }
}

#[gpui::test]
async fn opened_by_a_key_the_hosts_have_the_keyboard_and_escape_leaves_at_once(
    cx: &mut TestAppContext
) {
    let mut opened = Opened::new(cx).await;
    let button = opened
        .sidebar
        .read_with(opened.cx, |sidebar, _| sidebar.hosts.button.clone());
    opened.cx.update(|window, _| window.focus(&button));
    tap("enter", opened.cx);
    assert!(opened.is_open());
    let current = tab_of(&opened, HERE);
    assert!(opened.cx.update(|window, _| current.is_focused(window)));
    opened.after(OPENING);
    tap("escape", opened.cx);
    assert!(!opened.is_open());
    assert!(opened.cx.update(|window, _| button.is_focused(window)));
}

#[gpui::test]
async fn a_peeking_sidebar_stays_while_the_keyboard_is_in_it(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    opened.app.update(opened.cx, |app, cx| {
        app.shell.sidebar = SidebarPresence::Peeking;
        cx.notify();
    });
    opened.after(SLIDE);
    opened.after(SLIDE);
    opened.open_overview();
    tap("tab", opened.cx);
    tap("escape", opened.cx);
    if opened.is_open() {
        opened.app.update(opened.cx, |app, cx| {
            app.turn_overview(OverviewEvent::Back, cx);
        });
    }
    let far_away = point(px(1000.0), px(300.0));
    opened
        .cx
        .simulate_mouse_move(far_away, None, Modifiers::none());
    opened.after(SLIDE);
    let shell = opened.app.read_with(opened.cx, |app, _| app.shell);
    assert_eq!(shell.sidebar, SidebarPresence::Peeking);
}

#[gpui::test]
async fn the_host_button_has_a_menu_for_the_hosts(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    for (label, asks) in [("Manage hosts…", false), ("Add host…", true)] {
        let mut opened = Opened::new(&mut *cx).await;
        right_click("sidebar.hosts", opened.cx);
        menu.pick(label, opened.cx);
        opened.after(FRAME);
        let tab = SettingsTab::Remote;
        assert_eq!(opened.route(), Route::Settings { tab }, "{label}");
        assert_eq!(opened.asks_for_a_host(), asks, "{label}");
    }
}

#[gpui::test]
async fn the_top_of_the_rail_moves_the_window(cx: &mut TestAppContext) {
    let pulls: Rc<RefCell<Vec<WindowPull>>> = Rc::default();
    let seen = pulls.clone();
    let grip = WindowGrip::pulling(move |pull, _| seen.borrow_mut().push(pull));
    let (_, _, cx) = rail_alone(cx, grip).await;
    for (name, expected) in [
        ("hosts.top", vec![WindowPull::Move]),
        ("hosts.tab.lab", vec![]),
    ] {
        let from = cx.debug_bounds(name).expect(name).center();
        let to = point(from.x + px(20.0), from.y);
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        assert_eq!(pulls.take(), expected, "{name}");
    }
}

#[gpui::test]
async fn a_host_that_is_chosen_slides_in_with_the_list_that_was_kept(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    opened.open_overview();
    let rest = opened.left("sidebar.tree");
    assert!(!opened.has_drawn("sidebar.folder.lab-things"));
    press(opened.cx, "hosts.tab.lab");
    assert_eq!(opened.shown_host(), LAB);
    assert!(opened.has_drawn("sidebar.folder.lab-things"));
    opened.after(HALFWAY);
    let (coming, leaving) = (opened.left("sidebar.tree"), opened.left("sidebar.beside"));
    assert!(coming > rest && leaving < rest, "{leaving} | {coming}");
    assert_eq!(coming - leaving, SIDEBAR);
    opened.arrived().await;
    opened.after(SLIDE);
    opened.after(SLIDE);
    assert_eq!(opened.left("sidebar.tree"), rest);
}

#[gpui::test]
async fn nothing_in_the_list_of_a_host_works_before_quiver_is_there(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let mut opened = Opened::new(cx).await;
    opened.backend.answer_switches_with(|_| pending());
    opened.open_overview();
    press(opened.cx, "hosts.tab.lab");
    opened.after(SLIDE);
    opened.after(SLIDE);
    press(opened.cx, "sidebar.newFolder");
    press(opened.cx, "sidebar.folder.lab-things");
    right_click("sidebar.folder.lab-things", opened.cx);
    assert_eq!(menu.labels()[0], "Hide Sidebar");
    assert!(menu.is_off("New folder"));
    let is_open = opened.app.read_with(opened.cx, |app, _| {
        let trees = [HERE, LAB].map(|host| app.services.library.saved_tree(host));
        trees.map(|tree| tree.folders().all(|folder| folder.open))
    });
    assert_eq!(is_open, [true, true]);
    assert_eq!(opened.folders_of(HERE), [OF_HERE]);
    assert_eq!(opened.folders_of(LAB), [OF_LAB]);
}

#[gpui::test]
async fn the_list_beside_follows_the_fingers(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    turn_wheel(&mut opened, (0.0, 0.0), TouchPhase::Started);
    turn_wheel(&mut opened, (-60.0, 0.0), TouchPhase::Moved);
    assert!(opened.has_drawn("sidebar.folder.lab-things"));
    assert_eq!(
        opened.left("sidebar.beside") - opened.left("sidebar.tree"),
        SIDEBAR
    );
    assert_eq!(opened.shown_host(), HERE);
}

#[gpui::test]
async fn a_switch_that_fails_comes_back_and_says_so(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    opened.backend.refuse_the_certificate_of("nas");
    opened.open_overview();
    let rest = opened.left("sidebar.tree");
    press(opened.cx, "hosts.tab.lab");
    wait_for(&opened.app, opened.cx, |app| app.toast().is_some()).await;
    let toast = opened.app.read_with(opened.cx, |app, _| app.toast());
    assert_eq!(
        toast.unwrap().1,
        "Couldn't switch to Home Lab. The certificate of nas isn't valid."
    );
    assert_eq!(opened.shown_host(), HERE);
    opened.after(SLIDE);
    opened.after(SLIDE);
    assert_eq!(opened.left("sidebar.tree"), rest);
}

#[gpui::test]
async fn two_fingers_sideways_follow_and_then_switch(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    turn_wheel(&mut opened, (0.0, 0.0), TouchPhase::Started);
    turn_wheel(&mut opened, (-60.0, 0.0), TouchPhase::Moved);
    assert_eq!(opened.left("sidebar.tree"), -294.0 * 0.25);
    turn_wheel(&mut opened, (0.0, 0.0), TouchPhase::Ended);
    assert_eq!(opened.switches(), 0, "it was let go too early");
    opened.after(REST);
    turn_wheel(&mut opened, (0.0, 0.0), TouchPhase::Started);
    turn_wheel(&mut opened, (-200.0, 0.0), TouchPhase::Moved);
    turn_wheel(&mut opened, (0.0, 0.0), TouchPhase::Ended);
    opened.arrived().await;
}

#[gpui::test]
async fn pulling_the_list_down_opens_the_hosts_and_a_short_pull_springs_back(
    cx: &mut TestAppContext
) {
    let mut opened = Opened::new(cx).await;
    turn_wheel(&mut opened, (0.0, 100.0), TouchPhase::Moved);
    opened.after(REST);
    assert!(!opened.is_open());
    turn_wheel(&mut opened, (0.0, 100.0), TouchPhase::Moved);
    turn_wheel(&mut opened, (0.0, 100.0), TouchPhase::Moved);
    assert!(opened.is_open());
    opened.after(REST);
    turn_wheel(&mut opened, (0.0, -100.0), TouchPhase::Moved);
    turn_wheel(&mut opened, (0.0, -100.0), TouchPhase::Moved);
    assert!(!opened.is_open(), "a push closes it");
}

#[gpui::test]
async fn a_list_that_is_let_go_is_back_at_once_when_less_motion_is_wanted(cx: &mut TestAppContext) {
    for (wanted, still_slides) in [(WantedMotion::Full, true), (WantedMotion::Reduced, false)] {
        cx.update(|cx| wanted.install(cx));
        let mut opened = Opened::new(&mut *cx).await;
        turn_wheel(&mut opened, (0.0, 0.0), TouchPhase::Started);
        turn_wheel(&mut opened, (-60.0, 0.0), TouchPhase::Moved);
        assert_eq!(opened.left("sidebar.tree"), -294.0 * 0.25, "{wanted:?}");
        turn_wheel(&mut opened, (0.0, 0.0), TouchPhase::Ended);
        let slides = opened.app.read_with(opened.cx, |app, _| {
            app.crossing.read(|crossing| crossing.slide().is_some())
        });
        assert_eq!(slides, still_slides, "{wanted:?}");
    }
}

#[gpui::test]
async fn the_hosts_are_there_at_once_when_less_motion_is_wanted(cx: &mut TestAppContext) {
    for (wanted, left) in [
        (WantedMotion::Full, 294.0),
        (WantedMotion::Reduced, 294.0 + 110.0),
    ] {
        cx.update(|cx| wanted.install(cx));
        let mut opened = Opened::new(&mut *cx).await;
        press(opened.cx, "sidebar.hosts");
        opened.after(Duration::ZERO);
        assert_eq!(opened.left("page"), left, "{wanted:?}");
    }
}

#[gpui::test]
async fn the_tab_that_was_pressed_keeps_the_keyboard_as_the_current_one(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    opened.open_overview();
    let lab = tab_of(&opened, LAB);
    opened.cx.update(|window, _| window.focus(&lab));
    opened.cx.run_until_parked();
    tap("enter", opened.cx);
    opened.arrived().await;
    opened.after(SLIDE);
    assert_eq!(opened.shown_host(), LAB);
    assert!(opened.cx.update(|window, _| lab.is_focused(window)));
}

#[gpui::test]
async fn the_tab_of_a_removed_host_leaves_the_keyboard_to_the_rail(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx).await;
    let whole_window = place_around_the_window(&opened.app, opened.cx);
    opened.open_overview();
    let nas = tab_of(&opened, NAS);
    opened.cx.update(|window, _| window.focus(&nas));
    opened.cx.run_until_parked();
    let rail = opened
        .cx
        .update(|window, cx| CameFrom::now(window, cx)?.place(cx));
    assert!(rail.is_some() && rail != Some(whole_window));
    drop(nas);
    opened.app.read_with(opened.cx, |app, _| {
        let hosts = vec![local_connection(), remote(LAB, "Home Lab")];
        app.services.connections.set_from_event(hosts, HERE);
    });
    opened.cx.run_until_parked();
    assert_eq!(opened.cx.update(|window, cx| window.focused(cx)), rail);
    tap("enter", opened.cx);
    tap("enter", opened.cx);
    assert_eq!(opened.switches(), 0);
    tap("tab", opened.cx);
    let first = tab_of(&opened, HERE);
    assert!(opened.cx.update(|window, _| first.is_focused(window)));
}

#[gpui::test]
async fn a_readout_that_goes_leaves_the_keyboard_to_the_footer(cx: &mut TestAppContext) {
    let opened = Opened::new(cx).await;
    let button = opened
        .sidebar
        .read_with(opened.cx, |sidebar, _| sidebar.hosts.button.clone());
    opened.cx.update(|window, _| window.focus(&button));
    tap("tab", opened.cx);
    let readout = opened.cx.debug_bounds("sidebar.build-focused");
    assert!(readout.is_some(), "the readout has the keyboard");
    opened.app.update(opened.cx, |app, cx| {
        let mut setting = build_indicator(app);
        setting.set(false);
        save_build_indicator(app.services.key_value.as_ref(), &setting);
        cx.notify();
    });
    opened.cx.run_until_parked();
    tap("enter", opened.cx);
    tap("enter", opened.cx);
    assert!(!opened.app.read_with(opened.cx, |app, _| app.console_open));
    tap("tab", opened.cx);
    tap("enter", opened.cx);
    let settings = Route::Settings {
        tab: SettingsTab::General,
    };
    assert_eq!(opened.route(), settings);
}
