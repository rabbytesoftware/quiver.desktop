use gpui::TestAppContext;
use quiver_state::console::{LogField, LogLevel, LogRecord, NewEntry, BUFFER_CAP};
use serde_json::json;

use super::rig::Rig;
use crate::shell::testing::tap;
use crate::views::console::ConsoleDock;

const LINES: u64 = 200;
const OVER_THE_LOG: f32 = 500.0;
const OVER_THE_PAGE: f32 = 100.0;
const LINES_OF_JSON: f32 = 7.0;
const LINE_HEIGHT: f32 = 18.0;
const MOST_IN_SIGHT: usize = 20;

fn line(seq: u64) -> NewEntry {
    NewEntry::Log(LogRecord {
        seq,
        iso: "2026-10-11T09:30:01Z".into(),
        level: LogLevel::Info,
        component: "arrow".into(),
        msg: format!("line {seq}"),
        fields: vec![LogField {
            key: "took".into(),
            value: json!("3ms"),
        }],
    })
}

fn tall_line(seq: u64) -> NewEntry {
    let fields = (0..40).map(|key| LogField {
        key: key.to_string(),
        value: json!(key),
    });
    NewEntry::Log(LogRecord {
        seq,
        iso: String::new(),
        level: LogLevel::Info,
        component: String::new(),
        msg: String::new(),
        fields: fields.collect(),
    })
}

fn lines() -> Vec<NewEntry> {
    (0..LINES).map(line).collect()
}

#[gpui::test]
async fn a_press_on_a_line_of_the_log_opens_it_and_another_closes_it(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(lines());
    let (above, below) = (rig.count() - 9, rig.count() - 8);
    let closed = rig.height_of(above).unwrap();
    let first = rig.first_shown();
    rig.press_line(above);
    assert_eq!(rig.first_shown(), first);
    let open = rig.height_of(above).unwrap();
    assert_eq!(open, closed + LINES_OF_JSON * LINE_HEIGHT);
    rig.press_line(above);
    assert_eq!(rig.height_of(above), Some(closed));
    rig.press_line(below);
    rig.press_line(above);
    assert_eq!(rig.height_of(above), Some(open));
    let still_open = rig
        .dock
        .read_with(rig.cx, |dock, _| dock.controller.state.expanded_id);
    let id = |dock: &ConsoleDock| dock.controller.state.entries[above].id;
    assert_eq!(
        still_open,
        Some(rig.dock.read_with(rig.cx, |dock, _| id(dock)))
    );
}

#[gpui::test]
async fn a_line_opened_at_the_foot_comes_into_view(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(lines());
    let opened = rig.count() - 2;
    rig.press_line(opened);
    assert_eq!(rig.below_the_foot(opened), 0.0);
    rig.press_line(opened);
    rig.says(vec![line(LINES)]);
    assert!(rig.is_at_newest());
}

#[gpui::test]
async fn a_line_opened_at_the_head_comes_into_view_from_its_start(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(lines());
    rig.turn_the_wheel(OVER_THE_LOG, 210.0);
    let cut = rig.first_shown();
    assert!(rig.above_the_head(cut) > 0.0);
    rig.press_foot_of(cut);
    assert_eq!((rig.first_shown(), rig.above_the_head(cut)), (cut, 0.0));
}

#[gpui::test]
async fn a_line_taller_than_the_log_is_shown_from_its_start(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(lines());
    rig.says(vec![tall_line(LINES)]);
    let tall = rig.count() - 1;
    rig.press_line(tall);
    assert_eq!(rig.first_shown(), tall);
    assert!(rig.below_the_foot(tall) > 0.0);
}

#[gpui::test]
async fn a_tall_line_that_is_closed_from_its_middle_begins_at_the_top(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(vec![tall_line(LINES)]);
    let tall = rig.count() - 1;
    rig.says(lines());
    rig.scroll_to(tall);
    rig.press_line(tall);
    rig.turn_the_wheel(OVER_THE_LOG, -300.0);
    assert_eq!((rig.first_shown(), rig.above_the_head(tall)), (tall, 300.0));
    rig.press_foot_of_the_log();
    assert_eq!((rig.first_shown(), rig.above_the_head(tall)), (tall, 0.0));
    assert!(rig.height_of(tall).unwrap() < rig.view_height());
}

#[gpui::test]
async fn a_line_pressed_while_the_top_one_is_open_stays_under_the_pointer(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(lines());
    let top = 50;
    rig.scroll_to(top);
    rig.press_line(top);
    rig.turn_the_wheel(OVER_THE_LOG, -60.0);
    let pressed = top + 2;
    let stood = rig.above_the_head(pressed);
    rig.press_line(pressed);
    assert_eq!(rig.above_the_head(pressed), stood);
    let opened = |dock: &ConsoleDock| dock.controller.state.expanded_id;
    let id = |dock: &ConsoleDock| dock.controller.state.entries[pressed].id;
    rig.dock
        .read_with(rig.cx, |dock, _| assert_eq!(opened(dock), Some(id(dock))));
}

#[gpui::test]
async fn the_space_around_the_lines_scrolls_with_them(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.write("clear");
    tap("enter", rig.cx);
    rig.says((0..3).map(line).collect());
    let heights: Vec<_> = (0..3).map(|index| rig.height_of(index)).collect();
    assert_eq!(heights, [Some(26.0), Some(22.0), Some(26.0)]);
}

#[gpui::test]
async fn the_log_stays_at_its_newest_line_until_someone_scrolls_away(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(lines());
    assert!(rig.is_at_newest());
    rig.says(vec![line(LINES)]);
    assert!(rig.is_at_newest());

    rig.turn_the_wheel(OVER_THE_LOG, 200.0);
    let left_at = rig.first_shown();
    rig.says(lines());
    assert_eq!(rig.first_shown(), left_at);
    assert!(!rig.is_at_newest());

    rig.write("clear");
    tap("enter", rig.cx);
    rig.says(lines());
    assert!(rig.is_at_newest());

    rig.turn_the_wheel(OVER_THE_LOG, 200.0);
    rig.turn_the_wheel(OVER_THE_LOG, -200.0);
    rig.says(vec![line(LINES)]);
    assert!(rig.is_at_newest());
}

#[gpui::test]
async fn the_wheel_over_the_console_leaves_the_page_where_it_is(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.turn_the_wheel(OVER_THE_LOG, -120.0);
    assert_eq!(rig.page_moved_by(), 0.0);
    rig.turn_the_wheel(OVER_THE_PAGE, -120.0);
    assert_eq!(rig.page_moved_by(), -120.0);
}

#[gpui::test]
async fn a_far_turn_of_the_wheel_that_stops_short_of_the_newest_line_stays_there(
    cx: &mut TestAppContext
) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.says(lines());
    rig.turn_the_wheel(OVER_THE_LOG, 200.0);
    rig.says(lines());
    rig.turn_the_wheel(OVER_THE_LOG, -2000.0);
    let left_at = rig.first_shown();
    rig.says(vec![line(LINES)]);
    assert!(!rig.is_at_newest());
    assert_eq!(rig.first_shown(), left_at);
}

#[gpui::test]
async fn of_thousands_of_lines_only_those_in_sight_are_drawn(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx).await;
    rig.open();
    let more_than_kept = BUFFER_CAP as u64 + LINES;
    rig.says((0..more_than_kept).map(line).collect());
    assert_eq!(rig.count(), BUFFER_CAP);
    assert!(rig.is_at_newest());
    assert!(rig.drawn() <= MOST_IN_SIGHT, "{}", rig.drawn());
}
