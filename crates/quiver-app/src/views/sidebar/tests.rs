use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    point, px, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext,
    VisualTestContext,
};

use quiver_state::domain::ConnectionStatus;

use super::testing::open;
use crate::window::{WindowGrip, WindowPull};

fn drag(
    from: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    let to = point(from.x + px(20.0), from.y);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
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
