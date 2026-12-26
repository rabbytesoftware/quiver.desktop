use gpui::{point, px, Modifiers, TestAppContext};
use quiver_state::console::NewEntry;

use super::clipboard::copy_of;
use super::entries::{cancelled, out, record};
use super::keys::{CANCEL, SELECT_ALL};
use super::places::{END, HEAD, MESSAGE};
use super::rig::{run_a_command, with_only};
use crate::shell::testing::tap;

const SOURCE: f32 = 162.0;
const IN_THE_PROMPT: f32 = 5.0;

#[gpui::test]
async fn ctrl_c_copies_a_selection_and_ends_a_command_only_without_one(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx).await;
    run_a_command(&mut rig);
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.drag(from, to);
    let before = rig.count();
    assert_eq!(copy_of(&mut rig), Some("alpha".into()));
    assert_eq!(rig.count(), before);
    rig.press(from, 1, Modifiers::none());
    rig.let_go(from, 1);
    tap(CANCEL, rig.cx);
    assert_eq!(rig.newest(), cancelled());
}

#[gpui::test]
async fn the_menu_copies_the_selection_and_the_prompt_takes_it_away(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx).await;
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
async fn what_is_written_in_the_prompt_is_copied_from_it(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx).await;
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.drag(from, to);
    rig.write("list");
    assert!(!rig.has_a_selection());
    for (keys, wanted) in [("shift-left", "t"), (SELECT_ALL, "list")] {
        rig.drag(from, to);
        assert_eq!(copy_of(&mut rig), Some("alpha".into()));
        tap(keys, rig.cx);
        assert_eq!(copy_of(&mut rig), Some(wanted.into()));
    }
}

#[gpui::test]
async fn a_source_that_is_cut_is_copied_whole(cx: &mut TestAppContext) {
    let mut named = record("hello");
    if let NewEntry::Log(record) = &mut named {
        record.component = "a_source_longer_than_its_cell".into();
    }
    let mut rig = with_only(vec![named], cx).await;
    let (from, to) = (rig.on_line(0, SOURCE), rig.on_line(0, MESSAGE - 1.0));
    rig.drag(from, to);
    let whole = Some("a_source_longer_than_its_cell".into());
    assert_eq!(copy_of(&mut rig), whole);
}

#[gpui::test]
async fn a_command_brought_back_takes_the_selection_away(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx).await;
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
async fn a_copy_key_without_a_letter_selected_still_ends_what_runs(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha beta")], cx).await;
    run_a_command(&mut rig);
    let beside = rig.on_line(0, END);
    rig.click_times(2, beside);
    tap(CANCEL, rig.cx);
    assert_eq!((rig.newest(), rig.copied()), (cancelled(), None));
}

#[gpui::test]
async fn there_is_one_selection_and_the_copy_key_copies_it_while_a_command_runs(
    cx: &mut TestAppContext
) {
    let mut rig = with_only(vec![out("alpha")], cx).await;
    run_a_command(&mut rig);
    rig.write("list");
    let before = rig.count();
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    for _ in 0..2 {
        tap(SELECT_ALL, rig.cx);
        assert!(!rig.has_a_selection());
        assert_eq!(copy_of(&mut rig).as_deref(), Some("list"));
        rig.drag(from, to);
        assert_eq!(copy_of(&mut rig).as_deref(), Some("alpha"));
        tap("end", rig.cx);
        tap("shift-left", rig.cx);
        assert!(!rig.has_a_selection());
    }
    assert_eq!(rig.count(), before);
    tap("end", rig.cx);
    tap(CANCEL, rig.cx);
    assert_eq!(rig.newest(), cancelled());
}

#[gpui::test]
async fn a_press_beside_the_field_of_the_prompt_takes_the_selection_away(cx: &mut TestAppContext) {
    let mut rig = with_only(vec![out("alpha")], cx).await;
    let (from, to) = (rig.on_line(0, HEAD), rig.on_line(0, END));
    rig.drag(from, to);
    let beside = rig.past_the_foot(IN_THE_PROMPT) - point(px(1.0), px(0.0));
    rig.hold(beside);
    assert!(!rig.has_a_selection());
}

#[gpui::test]
async fn a_letter_made_of_several_signs_is_never_cut(cx: &mut TestAppContext) {
    for letter in ["e\u{301}", "⚠\u{fe0f}", "👨\u{200d}👩\u{200d}👧"] {
        let mut rig = with_only(vec![out(format!("{letter}x"))], cx).await;
        let from = rig.on_line(0, HEAD);
        let mut seen = Vec::new();
        for step in 0..60_u8 {
            let to = rig.on_line(0, MESSAGE + 2.0 * f32::from(step));
            rig.drag(from, to);
            let selected = rig.has_a_selection().then(|| copy_of(&mut rig).unwrap());
            seen.push(selected.unwrap_or_default());
        }
        seen.dedup();
        assert_eq!(seen, [String::new(), letter.into(), format!("{letter}x")]);
    }
}
