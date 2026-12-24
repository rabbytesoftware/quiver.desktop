use gpui::{point, px, Modifiers, TestAppContext};
use quiver_state::console::{LogFrame, NewEntry, Note, Tone};

use super::clipboard::{copy_of, with_line_ends};
use super::entries::{field, numbered, out, record};
use super::places::{END, HEAD, MESSAGE};
use super::rig::with_only;
use crate::views::console::copying::LINE_END;

const LINES: usize = 200;
const LAST_LETTER: f32 = 295.0;
const ALPHA: f32 = 250.0;
const BETA: f32 = 306.0;
const GAMMA: f32 = 350.0;
const OVER_THE_LOG: f32 = 600.0;
const ONE_STEP_MS: u64 = 32;

#[gpui::test]
async fn a_part_of_one_line_is_copied_as_it_is_seen(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha beta gamma")], cx).await;
    let from = rig.on_line(0, MESSAGE + 45.0);
    let to = rig.on_line(0, HEAD);
    rig.drag(from, to);
    assert_eq!(copy_of(&mut rig), Some("alpha ".into()));
}

#[gpui::test]
async fn several_lines_are_copied_with_all_their_columns_and_their_json(cx: &mut TestAppContext) {
    let command = NewEntry::Note {
        tone: Tone::Error,
        note: Note::Text("no way".into()),
    };
    let mut rig = with_only(vec![record("hello"), out("done"), command], cx).await;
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
    assert_eq!(copy_of(&mut rig), Some(wanted.join(LINE_END)));
}

#[gpui::test]
async fn a_selection_goes_over_lines_that_are_not_drawn(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx).await;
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
    assert_eq!(copy_of(&mut rig), Some(wanted.join(LINE_END)));
}

#[gpui::test]
async fn a_selection_stays_while_lines_arrive_and_the_log_stays_with_it(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx).await;
    let (from, to) = (rig.on_line(LINES - 3, HEAD), rig.on_line(LINES - 2, END));
    rig.hold(from);
    rig.pull(to);
    let first = rig.first_shown();
    rig.says(numbered(LINES..LINES + 30));
    assert_eq!(rig.first_shown(), first);
    rig.let_go(to, 1);
    rig.says(numbered(LINES + 30..LINES + 60));
    assert_eq!(rig.first_shown(), first);
    let wanted = with_line_ends(&format!("line {}\nline {}", LINES - 3, LINES - 2));
    assert_eq!(copy_of(&mut rig), Some(wanted));
}

#[gpui::test]
async fn a_drag_over_a_record_leaves_it_closed_and_a_click_opens_it_and_ends_the_selection(
    cx: &mut TestAppContext
) {
    let mut rig = with_only(vec![record("hello"), out("done")], cx).await;
    let (from, to) = (rig.on_line(0, MESSAGE), rig.on_line(0, END));
    rig.drag(from, to);
    assert_eq!(rig.expanded(), None);
    assert!(rig.has_a_selection());
    rig.press_line(0);
    assert!(rig.expanded().is_some());
    assert!(!rig.has_a_selection());
}

#[gpui::test]
async fn a_double_click_selects_a_word_and_leaves_its_record_as_it_was(cx: &mut TestAppContext) {
    let mut lines = numbered(0..LINES);
    lines.push(record("alpha beta"));
    let mut rig = with_only(lines, cx).await;
    let on_beta = rig.on_line(LINES, MESSAGE + 50.0);
    rig.click_times(2, on_beta);
    assert_eq!(rig.expanded(), None);
    assert_eq!(copy_of(&mut rig), Some("beta".into()));
}

#[gpui::test]
async fn a_drag_past_the_edge_scrolls_until_it_is_let_go(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx).await;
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
async fn a_drag_past_the_foot_scrolls_to_the_newest_line_and_no_further(cx: &mut TestAppContext) {
    let mut rig = with_only(numbered(0..LINES), cx).await;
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
    assert_eq!(copy_of(&mut rig), Some(wanted.join(LINE_END)));
}

#[gpui::test]
async fn a_double_click_keeps_its_word_when_the_pointer_moves(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha beta gamma")], cx).await;
    let on_beta = rig.on_line(0, MESSAGE + 60.0);
    rig.click_times(2, on_beta);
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
async fn the_presses_after_the_first_select_a_word_and_then_the_line_and_open_nothing(
    cx: &mut TestAppContext
) {
    let mut rig = with_only(
        vec![record("alpha beta"), record("gamma"), out("one two")],
        cx,
    )
    .await;
    rig.press_line(1);
    let open = rig.expanded();
    let last = rig.count() - 1;
    for (index, word, line) in [
        (0, "alpha", "then INFO arrow alpha beta"),
        (last, "one", "one two"),
    ] {
        let at = rig.on_line(index, MESSAGE + 5.0);
        for (times, wanted) in [(2, word), (3, line), (4, line)] {
            rig.click_times(times, at);
            assert_eq!(rig.expanded(), open, "{times}");
            assert_eq!(copy_of(&mut rig).as_deref(), Some(wanted), "{times}");
        }
    }
}

#[gpui::test]
async fn a_selection_that_was_taken_away_while_dragging_does_not_come_back(
    cx: &mut TestAppContext
) {
    let mut rig = with_only(vec![out("alpha"), out("beta")], cx).await;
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
async fn a_double_click_far_down_in_a_record_leaves_the_log_where_it_was(cx: &mut TestAppContext) {
    let mut tall = record("hello");
    if let NewEntry::Log(record) = &mut tall {
        record.fields = (0..40).map(field).collect();
    }
    let mut lines = numbered(0..LINES);
    lines.push(tall);
    lines.extend(numbered(0..LINES));
    let mut rig = with_only(lines, cx).await;
    rig.scroll_to(LINES);
    rig.press_line(LINES);
    rig.turn_the_wheel(OVER_THE_LOG, -300.0);
    let head = (rig.first_shown(), rig.above_the_head(LINES));
    assert_eq!(head, (LINES, 300.0));
    let list = rig.above_the_log(-100.0);
    rig.click_times(2, point(px(MESSAGE + 40.0), list.y));
    assert_eq!((rig.first_shown(), rig.above_the_head(LINES)), head);
    assert!(rig.has_a_selection());
}

#[gpui::test]
async fn another_host_ends_a_drag(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx).await;
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.hold(from);
    rig.pull(to);
    rig.go_to_another_host();
    rig.says(vec![out("beta")]);
    rig.pull(from);
    rig.pull(to);
    assert!(!rig.has_a_selection());
}

#[gpui::test]
async fn presses_where_no_letter_stands_select_nothing(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![record("alpha"), out("beta")], cx).await;
    rig.press_line(0);
    let (record, output) = (rig.on_line(0, END), rig.on_line(1, HEAD));
    let beside = rig.on_line(1, END);
    let below = output + point(px(MESSAGE), px(60.0));
    for at in [record, output, beside, below] {
        rig.click_times(2, at);
        assert!(!rig.has_a_selection(), "{at:?}");
    }
}

#[gpui::test]
async fn shift_and_a_click_keep_the_word_whichever_way_it_grows(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha beta gamma delta")], cx).await;
    let on_beta = rig.on_line(0, BETA);
    for (x, wanted) in [(ALPHA, "alpha beta"), (GAMMA, "beta gamma")] {
        rig.click_times(2, on_beta);
        let there = rig.on_line(0, x);
        rig.press(there, 1, Modifiers::shift());
        rig.let_go(there, 1);
        assert_eq!(copy_of(&mut rig).as_deref(), Some(wanted));
    }
}

#[gpui::test]
async fn a_drag_after_three_presses_grows_line_by_line(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("one"), out("two two"), out("three")], cx).await;
    let on_two = rig.on_line(1, MESSAGE + 5.0);
    for (index, wanted) in [(0, "one\ntwo two"), (2, "two two\nthree")] {
        rig.click_times(2, on_two);
        rig.press(on_two, 3, Modifiers::none());
        let there = rig.on_line(index, MESSAGE + 12.0);
        rig.pull(there);
        rig.let_go(there, 3);
        assert_eq!(copy_of(&mut rig), Some(with_line_ends(wanted)));
    }
}

#[gpui::test]
async fn a_core_that_starts_again_leaves_a_selection_in_sight(cx: &mut TestAppContext) {
    let mut lines = vec![record("before")];
    lines.extend(numbered(0..LINES));
    let mut rig = with_only(lines, cx).await;
    rig.scroll_to(50);
    let at = rig.on_line(52, MESSAGE + 5.0);
    rig.click_times(3, at);
    rig.dock.update(rig.cx, |dock, cx| {
        let restarted = LogFrame::Ready {
            seq: 1,
            reset: true,
        };
        dock.controller.state.ingest(vec![restarted]);
        cx.notify();
    });
    rig.cx.run_until_parked();
    assert_eq!(rig.first_shown(), 49);
    assert_eq!(copy_of(&mut rig).as_deref(), Some("line 51"));
}

#[gpui::test]
async fn a_window_that_loses_the_focus_ends_a_drag_and_keeps_what_was_selected(
    cx: &mut TestAppContext
) {
    let mut rig = with_only(numbered(0..LINES), cx).await;
    let (from, above) = (rig.on_line(LINES - 1, END), rig.above_the_log(200.0));
    rig.hold(from);
    rig.pull(above);
    rig.let_pass(ONE_STEP_MS);
    rig.cx.deactivate_window();
    let first = rig.first_shown();
    for _ in 0..3 {
        rig.let_pass(ONE_STEP_MS);
    }
    assert_eq!(rig.first_shown(), first);
    assert!(rig.has_a_selection());
}

#[gpui::test]
async fn a_drag_out_of_the_lines_still_takes_whole_words_and_lines(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("one two"), out("three four")], cx).await;
    let on_one = rig.on_line(0, MESSAGE + 5.0);
    let below = rig.on_line(1, MESSAGE + 10.0) + point(px(0.0), px(80.0));
    let above = rig.above_the_log(30.0) + point(px(MESSAGE + 10.0), px(0.0));
    let on_four = rig.on_line(1, MESSAGE + 60.0);
    let above_the_end = rig.above_the_log(30.0) + point(px(LAST_LETTER), px(0.0));
    for (from, times, to, wanted) in [
        (on_one, 2, below, "one two\nthree"),
        (on_one, 3, below, "one two\nthree four"),
        (on_four, 2, above, "one two\nthree four"),
        (on_four, 2, above_the_end, "two\nthree four"),
        (on_four, 3, above, "one two\nthree four"),
    ] {
        rig.click_times(times - 1, from);
        rig.press(from, times, Modifiers::none());
        rig.pull(to);
        rig.let_go(to, times);
        assert_eq!(copy_of(&mut rig), Some(with_line_ends(wanted)), "{times}");
    }
}

#[gpui::test]
async fn a_double_press_where_no_letter_stands_begins_a_drag_where_it_was(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("one two"), out("three four")], cx).await;
    let beside = rig.on_line(0, END);
    let below = rig.on_line(1, HEAD) + point(px(END), px(60.0));
    let under_three = rig.on_line(1, MESSAGE + 20.0) + point(px(0.0), px(60.0));
    let on_one = rig.on_line(0, MESSAGE + 5.0);
    let on_three = rig.on_line(1, MESSAGE + 10.0);
    for (from, times, to, wanted) in [
        (beside, 2, on_three, "\nthree"),
        (below, 2, on_three, "three four"),
        (below, 3, on_three, "three four"),
        (under_three, 2, on_one, "one two\nthree"),
        (under_three, 3, on_one, "one two\nthree four"),
    ] {
        rig.click_times(times - 1, from);
        rig.press(from, times, Modifiers::none());
        assert!(!rig.has_a_selection());
        rig.pull(to);
        rig.let_go(to, times);
        assert_eq!(copy_of(&mut rig), Some(with_line_ends(wanted)), "{times}");
    }
}

#[gpui::test]
async fn a_second_press_after_one_at_another_place_is_a_first_one(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![record("alpha"), record("beta")], cx).await;
    rig.press_line(0);
    let first = rig.expanded();
    let on_beta = rig.on_line(1, MESSAGE + 5.0);
    rig.press(on_beta, 2, Modifiers::none());
    assert!(!rig.has_a_selection());
    rig.let_go(on_beta, 2);
    assert_eq!(rig.expanded(), first.map(|first| first + 1));
}
