use std::time::Duration;

use gpui::{point, px, size, Entity, Modifiers, TestAppContext};
use gpui::{MouseButton, Pixels, Point, VisualTestContext};
use quiver_state::settings::SettingsTab;
use quiver_state::shell::{ShellSettings, SidebarPresence, SidebarSide};
use quiver_theme::Mode;

use super::*;
use crate::demo::testing::demo_app;
use crate::window::testing::{rooted, wear};

const WIDTH: f32 = 1200.0;
const HEIGHT: f32 = 800.0;
const MOST_TAB_STOPS: usize = 100;
const SLIDE: Duration = Duration::from_millis(200);

fn open(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let app = demo_app(cx);
    cx.update(|cx| wear(cx, Mode::Light));
    let model = app.clone();
    let (_, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
    cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    (app, cx)
}

fn let_it_slide(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(SLIDE);
    cx.update(|window, _| window.refresh());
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

fn move_to(
    x: f32,
    y: f32,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::none());
    cx.run_until_parked();
}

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

fn shell_of(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> ShellSettings {
    app.read_with(cx, |app, _| app.shell)
}

#[gpui::test]
fn hiding_gives_the_page_the_window_and_the_edge_brings_the_sidebar_over_it(
    cx: &mut TestAppContext
) {
    let (app, cx) = open(cx);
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
fn the_edge_resizes_closes_and_opens_the_sidebar(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
    let grip = cx.debug_bounds("sidebar.resize").unwrap().center();
    drag(grip, &[320.0, 394.0], cx);
    let moved = f64::from(f32::from(px(394.0) - grip.x));
    assert_eq!(shell_of(&app, cx).sidebar_width, (294.0 + moved).round());

    let grip = cx.debug_bounds("sidebar.resize").unwrap().center();
    drag(grip, &[300.0, 60.0], cx);
    assert_eq!(shell_of(&app, cx).sidebar, SidebarPresence::Hidden);
}

#[gpui::test]
fn the_keyboard_resizes_hides_and_shows_the_sidebar(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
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
fn on_the_right_everything_is_mirrored(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
    app.update(cx, |app, cx| app.put_sidebar_on(SidebarSide::Right, cx));
    cx.run_until_parked();
    let left_of =
        |name: &'static str, cx: &mut VisualTestContext| cx.debug_bounds(name).expect(name).left();
    assert_eq!(left_of("sidebar", cx), px(WIDTH - 294.0));
    assert!(left_of("sidebar.back", cx) < left_of("sidebar.toggle", cx));
    assert!(left_of("sidebar.build", cx) < left_of("sidebar.settings", cx));
}

#[gpui::test]
fn each_button_of_the_header_and_the_footer_does_its_work(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
    let settings = Route::Settings {
        tab: SettingsTab::General,
    };
    press("sidebar.settings", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &settings));
    press("sidebar.back", cx);
    let is_pressed = app.read_with(cx, |app, _| matches!(app.route(), Route::Settings { .. }));
    assert!(!is_pressed, "the hidden sidebar took a click");
    press("sidebar.forward", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &settings));
    press("sidebar.build", cx);
    app.read_with(cx, |app, _| assert!(app.console_open));
}
