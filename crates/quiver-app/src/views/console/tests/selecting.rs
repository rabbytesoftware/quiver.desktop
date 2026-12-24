use gpui::{point, px, Modifiers, TestAppContext};
use quiver_state::console::{
    ConsoleEffect, LogField, LogLevel, LogRecord, NewEntry, Note, Stream, Tone,
};

use super::rig::Rig;
use crate::shell::testing::tap;

const LINES: usize = 200;
const HEAD: f32 = 1.0;
const SOURCE: f32 = 162.0;
const MESSAGE: f32 = 246.0;
const END: f32 = 890.0;
const IN_THE_PROMPT: f32 = 5.0;
const COPY: &str = "ctrl-c";
const OVER_THE_LOG: f32 = 600.0;
const ONE_STEP_MS: u64 = 32;

fn out(text: impl Into<String>) -> NewEntry {
    NewEntry::Out {
        stream: Stream::Stdout,
        text: text.into(),
    }
}

fn numbered(lines: std::ops::Range<usize>) -> Vec<NewEntry> {
    lines.map(|line| out(format!("line {line}"))).collect()
}

fn record(msg: &str) -> NewEntry {
    NewEntry::Log(LogRecord {
        seq: 1,
        iso: "then".into(),
        level: LogLevel::Info,
        component: "arrow".into(),
        msg: msg.into(),
        fields: Vec::new(),
    })
}

fn field(key: u32) -> LogField {
    LogField {
        key: key.to_string(),
        value: key.into(),
    }
}

fn with_only(
    entries: Vec<NewEntry>,
    cx: &mut TestAppContext,
) -> Rig<'_> {
    let mut rig = Rig::new(cx);
    rig.open();
    rig.dock
        .update(rig.cx, |dock, _| dock.controller.state.clear());
    rig.says(entries);
    rig
}

fn copy_of(rig: &mut Rig) -> Option<String> {
    tap(COPY, rig.cx);
    rig.copied()
}

#[gpui::test]
fn a_part_of_one_line_is_copied_as_it_is_seen(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha beta gamma")], cx);
    let from = rig.on_line(0, MESSAGE + 45.0);
    let to = rig.on_line(0, HEAD);
    rig.drag(from, to);
    assert_eq!(copy_of(&mut rig), Some("alpha ".into()));
}

#[gpui::test]
fn several_lines_are_copied_with_all_their_columns_and_their_json(cx: &mut TestAppContext) {
    let command = NewEntry::Note {
        tone: Tone::Error,
        note: Note::Text("no way".into()),
    };
    let mut rig = with_only(vec![record("hello"), out("done"), command], cx);
    rig.press_line(0);
    let (from, to) = (rig.on_line(2, END), rig.above_the_log(0.0));
    rig.drag(from, to);
    let wanted = [
        "then INFO arrow hello",
        "{",
        "  \"time\": \"then\",",
        "  \"level\": \"info\",",
        "  \"component\": \"arrow\",",
        "  \"msg\": \"hello\"",
        "}",
        "done",
        "no way",
    ];
    assert_eq!(copy_of(&mut rig), Some(wanted.join("\n")));
}

#[gpui::test]
fn a_selection_goes_over_lines_that_are_not_drawn(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx);
    rig.scroll_to(3);
    let first = rig.on_line(3, HEAD);
    rig.press(first, 1, Modifiers::none());
    rig.let_go(first, 1);
    rig.scroll_to(LINES / 2);
    assert_eq!(rig.height_of(3), None);
    let last = rig.on_line(LINES / 2, END);
    rig.press(last, 1, Modifiers::shift());
    rig.let_go(last, 1);
    let wanted: Vec<String> = (3..=LINES / 2).map(|line| format!("line {line}")).collect();
    assert_eq!(copy_of(&mut rig), Some(wanted.join("\n")));
}

#[gpui::test]
fn a_selection_stays_while_lines_arrive_and_the_log_stays_with_it(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx);
    let (from, to) = (rig.on_line(LINES - 3, HEAD), rig.on_line(LINES - 2, END));
    rig.hold(from);
    rig.pull(to);
    let first = rig.first_shown();
    rig.says(numbered(LINES..LINES + 30));
    assert_eq!(rig.first_shown(), first);
    rig.let_go(to, 1);
    rig.says(numbered(LINES + 30..LINES + 60));
    assert_eq!(rig.first_shown(), first);
    let wanted = format!("line {}\nline {}", LINES - 3, LINES - 2);
    assert_eq!(copy_of(&mut rig), Some(wanted));
}

#[gpui::test]
fn a_drag_over_a_record_leaves_it_closed_and_a_click_opens_it_and_ends_the_selection(
    cx: &mut TestAppContext
) {
    let mut rig = with_only(vec![record("hello"), out("done")], cx);
    let (from, to) = (rig.on_line(0, MESSAGE), rig.on_line(0, END));
    rig.drag(from, to);
    assert_eq!(rig.expanded(), None);
    assert!(rig.has_a_selection());
    rig.press_line(0);
    assert!(rig.expanded().is_some());
    assert!(!rig.has_a_selection());
}

#[gpui::test]
fn a_double_click_selects_a_word_and_leaves_its_record_as_it_was(cx: &mut TestAppContext) {
    let mut lines = numbered(0..LINES);
    lines.push(record("alpha beta"));
    let mut rig = with_only(lines, cx);
    let on_beta = rig.on_line(LINES, MESSAGE + 50.0);
    rig.click_again(on_beta);
    assert_eq!(rig.expanded(), None);
    assert_eq!(copy_of(&mut rig), Some("beta".into()));
}

#[gpui::test]
fn a_drag_past_the_edge_scrolls_until_it_is_let_go(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx);
    let (from, above) = (rig.on_line(LINES - 1, END), rig.above_the_log(200.0));
    rig.hold(from);
    rig.pull(above);
    let mut first = rig.first_shown();
    for _ in 0..3 {
        rig.let_pass(ONE_STEP_MS);
        assert!(rig.first_shown() < first);
        first = rig.first_shown();
    }
    rig.let_pass(ONE_STEP_MS);
    let seen = rig.first_shown();
    rig.let_go(above, 1);
    rig.let_pass(ONE_STEP_MS);
    assert_eq!(rig.first_shown(), seen);
    let copied = copy_of(&mut rig).unwrap();
    assert_eq!(copied.lines().last(), Some("line 199"));
    assert_eq!(copied.lines().count(), LINES - seen);
}

#[gpui::test]
fn a_drag_past_the_foot_scrolls_to_the_newest_line_and_no_further(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx);
    rig.scroll_to(LINES - 30);
    let (from, below) = (rig.on_line(LINES - 30, HEAD), rig.past_the_foot(2000.0));
    rig.hold(from);
    rig.pull(below);
    for _ in 0..4 {
        rig.let_pass(ONE_STEP_MS);
    }
    assert!(rig.is_at_newest());
    rig.let_go(below, 1);
    let wanted: Vec<String> = (LINES - 30..LINES)
        .map(|line| format!("line {line}"))
        .collect();
    assert_eq!(copy_of(&mut rig), Some(wanted.join("\n")));
}

#[gpui::test]
fn ctrl_c_copies_a_selection_and_ends_a_command_only_without_one(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx);
    rig.dock.update(rig.cx, |dock, cx| {
        let started = dock.controller.submit("list", 0).unwrap();
        let line = "list".into();
        assert_eq!(started, [ConsoleEffect::StartExec { run: 0, line }]);
        cx.notify();
    });
    rig.cx.run_until_parked();
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.drag(from, to);
    let before = rig.count();
    assert_eq!(copy_of(&mut rig), Some("alpha".into()));
    assert_eq!(rig.count(), before);
    rig.press(from, 1, Modifiers::none());
    rig.let_go(from, 1);
    tap(COPY, rig.cx);
    let cancelled = NewEntry::Note {
        tone: Tone::Info,
        note: Note::Cancelled,
    };
    assert_eq!(rig.newest(), cancelled);
}

#[gpui::test]
fn the_menu_copies_the_selection_and_the_prompt_takes_it_away(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx);
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.drag(from, to);
    rig.cx.dispatch_action(crate::menu::Copy);
    rig.cx.run_until_parked();
    assert_eq!(rig.copied(), Some("alpha".into()));
    let prompt = rig.past_the_foot(IN_THE_PROMPT) - point(px(MESSAGE), px(0.0));
    rig.hold(prompt);
    rig.let_go(prompt, 1);
    assert!(!rig.has_a_selection());
}

#[gpui::test]
fn what_is_written_in_the_prompt_is_copied_from_it(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx);
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.drag(from, to);
    rig.write("list");
    assert!(!rig.has_a_selection());
    for (keys, wanted) in [("shift-left", "t"), ("ctrl-a", "list")] {
        rig.drag(from, to);
        assert_eq!(copy_of(&mut rig), Some("alpha".into()));
        tap(keys, rig.cx);
        assert_eq!(copy_of(&mut rig), Some(wanted.into()));
    }
}

#[gpui::test]
fn a_double_click_keeps_its_word_when_the_pointer_moves(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha beta gamma")], cx);
    let on_beta = rig.on_line(0, MESSAGE + 60.0);
    rig.click_again(on_beta);
    for (x, wanted) in [
        (61.0, "beta"),
        (50.0, "beta"),
        (2.0, "alpha beta"),
        (200.0, "beta gamma"),
    ] {
        rig.press(on_beta, 1, Modifiers::none());
        rig.let_go(on_beta, 1);
        rig.press(on_beta, 2, Modifiers::none());
        let to = rig.on_line(0, MESSAGE + x);
        rig.pull(to);
        rig.let_go(to, 2);
        assert_eq!(copy_of(&mut rig).as_deref(), Some(wanted), "{x}");
    }
}

#[gpui::test]
fn a_double_click_leaves_another_record_open_and_a_third_click_is_one_again(
    cx: &mut TestAppContext
) {
    let mut rig = with_only(vec![record("alpha"), record("beta")], cx);
    rig.press_line(0);
    let first = rig.expanded();
    let on_beta = rig.on_line(1, MESSAGE + 5.0);
    rig.click_again(on_beta);
    assert_eq!(rig.expanded(), first);
    rig.press(on_beta, 3, Modifiers::none());
    rig.let_go(on_beta, 3);
    assert_eq!(rig.expanded(), first.map(|first| first + 1));
    assert!(!rig.has_a_selection());
}

#[gpui::test]
fn a_source_that_is_cut_is_copied_whole(cx: &mut TestAppContext) {
    let mut named = record("hello");
    if let NewEntry::Log(record) = &mut named {
        record.component = "a_source_longer_than_its_cell".into();
    }
    let mut rig = with_only(vec![named], cx);
    let (from, to) = (rig.on_line(0, SOURCE), rig.on_line(0, MESSAGE - 1.0));
    rig.drag(from, to);
    let whole = Some("a_source_longer_than_its_cell".into());
    assert_eq!(copy_of(&mut rig), whole);
}

#[gpui::test]
fn a_selection_that_was_taken_away_while_dragging_does_not_come_back(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha"), out("beta")], cx);
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(1, END));
    rig.hold(from);
    rig.pull(to);
    rig.write("list");
    rig.let_go(to, 1);
    assert!(!rig.has_a_selection());
    rig.hold(from);
    rig.pull(to);
    rig.dock
        .update(rig.cx, |dock, _| dock.controller.state.clear());
    rig.says(vec![out("gamma"), out("delta")]);
    rig.pull(to);
    assert!(!rig.has_a_selection());
}

#[gpui::test]
fn a_command_brought_back_takes_the_selection_away(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx);
    rig.dock.update(rig.cx, |dock, _| {
        dock.controller.state.remember("list");
    });
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.drag(from, to);
    tap("up", rig.cx);
    assert_eq!(rig.written(), "list");
    assert!(!rig.has_a_selection());
}

#[gpui::test]
fn a_double_click_far_down_in_a_record_leaves_the_log_where_it_was(cx: &mut TestAppContext) {
    let mut tall = record("hello");
    if let NewEntry::Log(record) = &mut tall {
        record.fields = (0..40).map(field).collect();
    }
    let mut lines = numbered(0..LINES);
    lines.push(tall);
    lines.extend(numbered(0..LINES));
    let mut rig = with_only(lines, cx);
    rig.scroll_to(LINES);
    rig.press_line(LINES);
    rig.turn_the_wheel(OVER_THE_LOG, -300.0);
    let head = (rig.first_shown(), rig.above_the_head(LINES));
    assert_eq!(head, (LINES, 300.0));
    let list = rig.above_the_log(-100.0);
    rig.click_again(point(px(MESSAGE + 40.0), list.y));
    assert_eq!((rig.first_shown(), rig.above_the_head(LINES)), head);
    assert!(rig.has_a_selection());
}

#[gpui::test]
fn another_host_ends_a_drag(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx);
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.hold(from);
    rig.pull(to);
    rig.app.read_with(rig.cx, |model, _| {
        let connections = &model.services.connections;
        connections.set_from_event(connections.snapshot().connections, "mock-home-lab");
    });
    rig.cx.run_until_parked();
    rig.says(vec![out("beta")]);
    rig.pull(from);
    rig.pull(to);
    assert!(!rig.has_a_selection());
}
