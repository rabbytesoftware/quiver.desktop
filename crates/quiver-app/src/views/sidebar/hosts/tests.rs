use std::time::Duration;

use gpui::{point, px, Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, TouchPhase};
use quiver_state::settings::SettingsTab;
use quiver_state::shell::{SidebarPresence, SidebarSide};

use super::testing::{Opened, HEIGHT, LAB};
use crate::model::Route;
use crate::views::starting::testing::{press, wait_for};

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

#[gpui::test]
fn the_host_button_moves_the_window_aside_for_the_hosts(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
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
    assert_eq!(folders, 1);
}

#[gpui::test]
fn back_the_page_and_hiding_the_sidebar_close_the_overview(cx: &mut TestAppContext) {
    for closes in ["hosts.rail-back", "page", "sidebar.toggle"] {
        let mut opened = Opened::new(&mut *cx);
        opened.open_overview();
        press(opened.cx, closes);
        assert!(!opened.is_open(), "{closes}");
    }
}

#[gpui::test]
fn on_the_right_the_hosts_come_in_from_the_right(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
    opened.app.update(opened.cx, |app, cx| {
        app.put_sidebar_on(SidebarSide::Right, cx);
    });
    opened.open_overview();
    assert_eq!(opened.left("page"), -110.0);
    assert_eq!(opened.left("hosts.tab.lab"), 1200.0 - 110.0 + 8.0);
}

#[gpui::test]
fn a_peeking_sidebar_stays_while_the_hosts_are_shown(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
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
fn add_host_goes_to_the_settings_of_remote_control(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
    opened.open_overview();
    press(opened.cx, "hosts.add");
    assert!(!opened.is_open());
    let tab = SettingsTab::Remote;
    assert_eq!(opened.route(), Route::Settings { tab });
}

#[gpui::test]
async fn a_host_that_is_chosen_slides_in(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
    opened.open_overview();
    let rest = opened.left("sidebar.tree");
    press(opened.cx, "hosts.tab.lab");
    opened.arrived().await;
    opened.app.update(opened.cx, |app, _| {
        app.services.library.enter(LAB);
    });
    opened.after(SLIDE);
    opened.after(SLIDE);
    assert_eq!(opened.left("sidebar.tree"), rest);
}

#[gpui::test]
async fn a_switch_that_fails_comes_back_and_says_so(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
    opened.backend.refuse_the_certificate_of("nas");
    opened.open_overview();
    let rest = opened.left("sidebar.tree");
    press(opened.cx, "hosts.tab.lab");
    wait_for(&opened.app, opened.cx, |app| app.toast().is_some()).await;
    let toast = opened.app.read_with(opened.cx, |app, _| app.toast());
    assert_eq!(toast.unwrap().1, "The certificate of nas isn't valid");
    opened.after(SLIDE);
    opened.after(SLIDE);
    assert_eq!(opened.left("sidebar.tree"), rest);
}

#[gpui::test]
async fn two_fingers_sideways_follow_and_then_switch(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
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
fn pulling_the_list_down_opens_the_hosts_and_a_short_pull_springs_back(cx: &mut TestAppContext) {
    let mut opened = Opened::new(cx);
    turn_wheel(&mut opened, (0.0, 100.0), TouchPhase::Moved);
    opened.after(REST);
    assert!(!opened.is_open());
    turn_wheel(&mut opened, (0.0, 100.0), TouchPhase::Moved);
    turn_wheel(&mut opened, (0.0, 100.0), TouchPhase::Moved);
    assert!(opened.is_open());
}
