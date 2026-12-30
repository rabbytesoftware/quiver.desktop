use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    point, px, size, Entity, Modifiers, MouseButton, MouseExitEvent, Pixels, Point, TestAppContext,
    VisualTestContext,
};
use quiver_state::settings::RemoteControl;
use quiver_state::shell::{SidebarPresence, SidebarSide};
use quiver_state::sidebar::OverviewEvent;
use quiver_ui::{tell_in_alert, AlertNotice, AlertSight};

use crate::model::{AppModel, Route};
use crate::shell::testing::{
    let_it_slide, let_the_console_in, move_to, open, press, shell_of, tap, HEIGHT, WIDTH,
};
use crate::shell::PointerWatch;
use crate::views::alert_in_hand::AlertInHand;

const MOST_TAB_STOPS: usize = 100;

fn drag(
    from: Point<Pixels>,
    along: &[f32],
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for x in along {
        cx.simulate_mouse_move(point(px(*x), from.y), MouseButton::Left, Modifiers::none());
    }
    let end = along.last().map_or(from.x, |x| px(*x));
    cx.simulate_mouse_up(point(end, from.y), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

fn hide_and_leave(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.update(cx, |app, cx| app.hide_sidebar(cx));
    move_to(600.0, 300.0, cx);
    let_it_slide(cx);
    assert_eq!(shell_of(app, cx).sidebar, SidebarPresence::Hidden);
}

fn peek(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    move_to(2.0, 300.0, cx);
    let_it_slide(cx);
    assert_eq!(shell_of(app, cx).sidebar, SidebarPresence::Peeking);
}

fn step(
    go: fn(&mut gpui::Window),
    cx: &mut VisualTestContext,
) {
    cx.update(|window, _| go(window));
    cx.run_until_parked();
}

#[gpui::test]
async fn hiding_gives_the_page_the_window_and_the_edge_brings_the_sidebar_over_it(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    assert_eq!(cx.debug_bounds("page").unwrap().left(), px(294.0));

    press("sidebar.toggle", cx);
    assert_eq!(cx.debug_bounds("page").unwrap().left(), px(0.0));
    let settings = cx.debug_bounds("sidebar.settings").unwrap().center();
    let_it_slide(cx);
    cx.simulate_click(settings, Modifiers::none());
    let is_pressed = app.read_with(cx, |app, _| matches!(app.route(), Route::Settings { .. }));
    assert!(!is_pressed, "the hidden sidebar took a click");

    move_to(2.0, 300.0, cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Peeking);
    let_it_slide(cx);
    let card = cx.debug_bounds("sidebar-card").unwrap();
    assert_eq!((card.left(), card.top()), (px(8.0), px(8.0)));
    assert_eq!(card.size, size(px(294.0), px(HEIGHT - 16.0)));

    move_to(600.0, 300.0, cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
    move_to(2.0, 300.0, cx);
    let_it_slide(cx);
    press("sidebar.toggle", cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Docked);
}

#[gpui::test]
async fn the_edge_resizes_closes_and_opens_the_sidebar(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let grip = cx.debug_bounds("sidebar.resize").unwrap().center();
    drag(grip, &[320.0, 394.0], cx);
    let moved = f64::from(f32::from(px(394.0) - grip.x));
    assert_eq!(shell_of(&app, cx).sidebar_width, (294.0 + moved).round());

    let grip = cx.debug_bounds("sidebar.resize").unwrap().center();
    drag(grip, &[300.0, 60.0], cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
}

#[gpui::test]
async fn the_keyboard_resizes_hides_and_shows_the_sidebar(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let is_wider = (0..MOST_TAB_STOPS).any(|_| {
        cx.update(|window, _| window.focus_next());
        cx.simulate_keystrokes("right");
        shell_of(&app, cx).sidebar_width > 294.0
    });
    assert!(is_wider, "no tab stop resizes the sidebar");
    cx.simulate_keystrokes("home");
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
    cx.simulate_keystrokes("enter");
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Docked);
}

#[gpui::test]
async fn on_the_right_everything_is_mirrored(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    app.update(cx, |app, cx| app.put_sidebar_on(SidebarSide::Right, cx));
    cx.run_until_parked();
    let left_of =
        |name: &'static str, cx: &mut VisualTestContext| cx.debug_bounds(name).expect(name).left();
    assert_eq!(left_of("sidebar", cx), px(WIDTH - 294.0));
    assert!(left_of("sidebar.back", cx) < left_of("sidebar.toggle", cx));
    assert!(left_of("sidebar.build", cx) < left_of("sidebar.settings", cx));
}

#[gpui::test]
async fn the_keyboard_alone_brings_a_hidden_sidebar_back_from_the_page(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    hide_and_leave(&app, cx);
    step(gpui::Window::focus_prev, cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
    step(gpui::Window::focus_next, cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Peeking);
    move_to(700.0, 300.0, cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Peeking);
    step(gpui::Window::focus_prev, cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
    step(gpui::Window::focus_next, cx);
    tap("enter", cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Docked);
}

#[gpui::test]
async fn a_press_on_the_page_and_a_pointer_that_leaves_the_window_send_the_card_away(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    hide_and_leave(&app, cx);
    peek(&app, cx);
    cx.simulate_click(point(px(700.0), px(300.0)), Modifiers::none());
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
    for (x, expected) in [
        (100.0, SidebarPresence::Peeking),
        (-1.0, SidebarPresence::Hidden),
    ] {
        peek(&app, cx);
        cx.simulate_event(MouseExitEvent {
            position: point(px(x), px(300.0)),
            pressed_button: None,
            modifiers: Modifiers::none(),
        });
        assert_eq!(shell_of(&app, cx).sidebar, expected, "left at {x}");
    }
}

#[gpui::test]
async fn a_peeking_sidebar_stays_while_the_pointer_is_seen_in_the_window_and_goes_with_it(
    cx: &mut TestAppContext
) {
    let is_inside = Rc::new(Cell::new(true));
    let seen = is_inside.clone();
    cx.update(|cx| PointerWatch::install(cx, move |_| seen.get()));
    let (app, cx) = open(cx).await;
    hide_and_leave(&app, cx);
    peek(&app, cx);
    for (inside, expected) in [
        (true, SidebarPresence::Peeking),
        (false, SidebarPresence::Hidden),
    ] {
        is_inside.set(inside);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(shell_of(&app, cx).sidebar, expected);
    }
}

#[gpui::test]
async fn a_press_in_the_console_is_none_on_the_page(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    hide_and_leave(&app, cx);
    app.update(cx, |app, cx| app.set_console_open(true, cx));
    cx.run_until_parked();
    let_the_console_in(cx);
    let page = cx.debug_bounds("page").unwrap();
    peek(&app, cx);
    press("console.input", cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Peeking);
    let on_the_page = page.origin + point(px(600.0), px(300.0));
    cx.simulate_click(on_the_page, Modifiers::none());
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
}

#[gpui::test]
async fn a_press_in_the_console_leaves_the_hosts_open(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    app.update(cx, |app, cx| {
        app.remote_control = RemoteControl::On;
        app.set_console_open(true, cx);
        app.turn_overview(OverviewEvent::HostButton, cx);
    });
    cx.run_until_parked();
    let_it_slide(cx);
    let_the_console_in(cx);
    let is_open = |cx: &VisualTestContext| app.read_with(cx, |app, _| app.overview.is_open());
    press("console.input", cx);
    assert!(is_open(cx));
    let page = cx.debug_bounds("page").unwrap();
    cx.simulate_click(page.origin + point(px(300.0), px(300.0)), Modifiers::none());
    assert!(!is_open(cx));
}

#[gpui::test]
async fn the_sidebar_the_keyboard_brought_stays_while_its_window_has_an_alert(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx).await;
    let alert = cx.update(|_, cx| AlertInHand::install(cx));
    hide_and_leave(&app, cx);
    step(gpui::Window::focus_next, cx);
    let focused = cx.update(|window, cx| window.focused(cx));
    assert!(focused.is_some());

    let notice = AlertNotice {
        title: "not saved a.txt".into(),
        message: None,
        agree: "OK".into(),
    };
    cx.update(|window, cx| tell_in_alert(notice, |_, _, _| {}, window, cx));
    cx.run_until_parked();
    move_to(700.0, 300.0, cx);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), None);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Peeking);

    alert.sight(AlertSight::Seen, cx);
    assert_eq!(cx.update(|window, cx| window.focused(cx)), focused);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Peeking);
}
