use gpui::{point, px, size, Modifiers, TestAppContext};
use quiver_state::console::{LogField, LogLevel, LogRecord, NewEntry};
use quiver_ui::{ConsoleStage, WantedMotion};
use serde_json::json;

use super::rig::Rig;

const HALF: u64 = 166;
const A_QUARTER: u64 = 83;
const HEIGHT: f32 = 340.0;
const NEAR: f32 = 1.5;
const STANDS_AT: f32 = 758.0;
const PAGE: f32 = 800.0;
const LINES: u64 = 60;

fn lines() -> Vec<NewEntry> {
    let line = |seq| LogRecord {
        seq,
        iso: "2026-10-11T09:30:01Z".into(),
        level: LogLevel::Error,
        component: "arrow".into(),
        msg: format!("line {seq}"),
        fields: vec![LogField {
            key: "took".into(),
            value: json!("3ms"),
        }],
    };
    (0..LINES).map(|seq| NewEntry::Log(line(seq))).collect()
}

fn lowered_by(rig: &Rig<'_>) -> f32 {
    rig.foot_of_the_log() - STANDS_AT
}

fn hides_the_foot_of_the_page(rig: &Rig<'_>) -> bool {
    let foot = rig.dock.read_with(rig.cx, |dock, _| dock.page_foot());
    foot.is_hidden()
}

fn is_near(
    found: f32,
    wanted: f32,
) -> bool {
    (found - wanted).abs() <= NEAR
}

fn after(
    rig: &mut Rig<'_>,
    milliseconds: u64,
) -> f32 {
    rig.let_pass(milliseconds);
    rig.draw();
    lowered_by(rig)
}

async fn with_lines(cx: &mut TestAppContext) -> Rig<'_> {
    let rig = Rig::new(cx).await;
    rig.dock
        .update(rig.cx, |dock, _| dock.controller.state.push(lines()));
    rig
}

#[gpui::test]
async fn the_console_comes_in_from_beyond_the_foot_as_one_sheet(cx: &mut TestAppContext) {
    let mut rig = with_lines(cx).await;
    rig.press_for_the_console(true);
    assert_eq!(lowered_by(&rig), HEIGHT);
    let first = (rig.is_at_newest(), rig.view_height(), rig.first_shown());
    assert!(first.0);
    assert!(is_near(after(&mut rig, HALF), HEIGHT / 2.0));
    let on_the_way = (rig.is_at_newest(), rig.view_height(), rig.first_shown());
    assert_eq!(on_the_way, first);
    assert_eq!(after(&mut rig, HALF + 1), 0.0);
    let there = (rig.is_at_newest(), rig.view_height(), rig.first_shown());
    assert_eq!((there, rig.stage()), (first, Some(ConsoleStage::OPEN)));
    assert!(hides_the_foot_of_the_page(&rig));
}

#[gpui::test]
async fn it_goes_out_the_same_way_and_is_not_drawn_afterwards(cx: &mut TestAppContext) {
    let mut rig = with_lines(cx).await;
    rig.open();
    rig.press_for_the_console(false);
    assert_eq!(lowered_by(&rig), 0.0);
    assert!(is_near(after(&mut rig, HALF), HEIGHT / 2.0));
    rig.let_pass(HALF + 1);
    rig.draw();
    assert_eq!(rig.stage(), None);
    assert!(!hides_the_foot_of_the_page(&rig));
}

#[gpui::test]
async fn pressed_on_the_way_it_turns_round_where_it_is(cx: &mut TestAppContext) {
    let mut rig = with_lines(cx).await;
    rig.press_for_the_console(true);
    let mut stands = after(&mut rig, HALF);
    for (is_wanted, moves_by) in [(false, 85.0), (true, -85.0), (false, 85.0)] {
        rig.press_for_the_console(is_wanted);
        assert_eq!(lowered_by(&rig), stands, "it doesn't jump");
        let then = after(&mut rig, A_QUARTER);
        assert!(is_near(then - stands, moves_by), "{stands} {then}");
        stands = then;
    }
}

#[gpui::test]
async fn a_console_on_a_low_page_moves_at_the_same_speed(cx: &mut TestAppContext) {
    let mut rig = with_lines(cx).await;
    rig.cx.simulate_resize(size(px(900.0), px(170.0)));
    rig.press_for_the_console(true);
    let stands_at = 128.0;
    assert!(is_near(rig.foot_of_the_log() - stands_at, 170.0));
    after(&mut rig, A_QUARTER);
    assert!(is_near(rig.foot_of_the_log() - stands_at, 85.0));
    after(&mut rig, A_QUARTER + 1);
    assert_eq!(rig.foot_of_the_log(), stands_at);
}

#[gpui::test]
async fn it_is_there_and_gone_at_once_when_less_motion_is_wanted(cx: &mut TestAppContext) {
    cx.update(|cx| WantedMotion::Reduced.install(cx));
    let mut rig = with_lines(cx).await;
    rig.press_for_the_console(true);
    assert_eq!(
        (lowered_by(&rig), rig.stage()),
        (0.0, Some(ConsoleStage::OPEN))
    );
    rig.press_for_the_console(false);
    assert_eq!(rig.stage(), None);
}

#[gpui::test]
async fn the_keyboard_comes_and_goes_with_the_press(cx: &mut TestAppContext) {
    let mut rig = with_lines(cx).await;
    let page = rig.page.read_with(rig.cx, |page, _| page.focus.clone());
    rig.cx.update(|window, _| window.focus(&page));
    rig.press_for_the_console(true);
    assert!(rig.has_keyboard());
    rig.write("li");
    assert_eq!((rig.written().as_str(), lowered_by(&rig)), ("li", HEIGHT));
    rig.press_for_the_console(false);
    assert!(rig.cx.update(|window, _| page.is_focused(window)));
}

#[gpui::test]
async fn while_it_goes_out_it_takes_nothing_and_the_page_under_it_does(cx: &mut TestAppContext) {
    let mut rig = with_lines(cx).await;
    rig.open();
    rig.press_for_the_console(false);
    let (row, height) = (rig.count() - 2, rig.height_of(rig.count() - 2));
    rig.press_line(row);
    assert_eq!(rig.height_of(row), height, "no line opens");
    let prompt = point(px(300.0), px(PAGE - 20.0));
    rig.cx.simulate_click(prompt, Modifiers::none());
    rig.write("list");
    assert_eq!((rig.has_keyboard(), rig.written()), (false, String::new()));
    rig.turn_the_wheel(PAGE - 100.0, -50.0);
    assert_eq!((rig.page_moved_by(), lowered_by(&rig)), (-50.0, 0.0));
}

#[gpui::test]
async fn the_keyboard_can_not_walk_into_it_while_it_goes_out(cx: &mut TestAppContext) {
    let mut rig = with_lines(cx).await;
    rig.open();
    rig.press_for_the_console(false);
    rig.cx.update(|window, _| window.focus_next());
    rig.write("list");
    assert_eq!((rig.has_keyboard(), rig.written()), (false, String::new()));
}
