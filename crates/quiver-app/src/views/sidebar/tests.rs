use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    point, px, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext,
    VisualTestContext,
};

use quiver_state::domain::ConnectionStatus;
use quiver_state::shell::SidebarPresence;
use quiver_ui::HostPanes;

use super::testing::open;
use crate::views::menus::testing::{right_click, MenuInHand};
use crate::window::{WindowGrip, WindowPull};

const ANOTHER_HOST: &str = "lab";

fn drag(
    from: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    let to = point(from.x + px(20.0), from.y);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
}

fn let_it_arrive(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(HostPanes::SLIDE);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

#[gpui::test]
async fn only_the_empty_places_of_the_sidebar_move_the_window(cx: &mut TestAppContext) {
    let (_, sidebar, cx) = open(cx).await;
    let pulls: Rc<RefCell<Vec<WindowPull>>> = Rc::default();
    let seen = pulls.clone();
    sidebar.update(cx, |sidebar, _| {
        sidebar.grip = WindowGrip::pulling(move |pull, _| seen.borrow_mut().push(pull));
    });
    let bounds =
        |name: &'static str, cx: &mut VisualTestContext| cx.debug_bounds(name).expect(name);
    let toggle = bounds("sidebar.toggle", cx);
    let header = point(toggle.right() + px(40.0), toggle.center().y);
    let settings = bounds("sidebar.settings", cx);
    let foot = point(settings.right() + px(40.0), settings.center().y);
    let row = bounds("sidebar.row.github.com/acme/other", cx);
    let below_the_rows = point(row.center().x, row.bottom() + px(60.0));
    for place in [header, foot, below_the_rows] {
        drag(place, cx);
        assert_eq!(pulls.take(), [WindowPull::Move], "{place:?}");
    }
    let field = bounds("sidebar.search", cx).center();
    for place in [row.center(), settings.center(), toggle.center(), field] {
        drag(place, cx);
        assert_eq!(pulls.take(), [], "{place:?}");
    }
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: header,
        click_count: 2,
        ..MouseDownEvent::default()
    });
    assert_eq!(pulls.take(), [WindowPull::Zoom]);
}

#[gpui::test]
async fn a_list_that_stands_still_is_an_empty_place_too(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let (app, sidebar, cx) = open(cx).await;
    let pulls: Rc<RefCell<Vec<WindowPull>>> = Rc::default();
    let seen = pulls.clone();
    sidebar.update(cx, |sidebar, _| {
        sidebar.grip = WindowGrip::pulling(move |pull, _| seen.borrow_mut().push(pull));
    });
    app.read_with(cx, |app, _| {
        app.crossing
            .update(|crossing| crossing.moved_to(ANOTHER_HOST));
    });
    cx.run_until_parked();
    let_it_arrive(cx);
    let bar = cx
        .debug_bounds("sidebar.unread.0")
        .expect("a list nobody read shows bars");
    drag(bar.center(), cx);
    assert_eq!(pulls.take(), [WindowPull::Move]);
    right_click("sidebar.unread.0", cx);
    assert!(menu.is_off("New folder"));
    menu.pick("Hide Sidebar", cx);
    let shell = app.read_with(cx, |app, _| app.shell);
    assert_eq!(shell.sidebar, SidebarPresence::Hidden);
}

#[gpui::test]
async fn the_list_says_at_once_that_its_host_is_away(cx: &mut TestAppContext) {
    let (app, _, cx) = open(cx).await;
    assert!(cx.debug_bounds("sidebar.notice.retry").is_none());
    app.read_with(cx, |app, _| {
        let status = &app.services.status;
        status.set_status(ConnectionStatus::Disconnected);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("sidebar.notice.retry").is_some());
}
