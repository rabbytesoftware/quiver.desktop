use gpui::{Context, TestAppContext};
use quiver_state::console::{ConsoleCommand, ConsoleEffect, NewEntry, Note, Support, Tone};

use super::entries::{CANCEL, SELECT_ALL};
use super::rig::{Rig, NOW};
use crate::model::AppModel;
use crate::shell::testing::tap;
use crate::views::console::ConsoleDock;

#[gpui::test]
fn an_opened_console_has_the_keyboard_and_escape_closes_it(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    assert!(!rig.has_keyboard());
    rig.open();
    assert!(rig.has_keyboard());
    tap("escape", rig.cx);
    assert!(!rig.app.read_with(rig.cx, |model, _| model.console_open));
    assert!(!rig.has_keyboard());
}

#[gpui::test]
fn a_closed_console_gives_the_keyboard_back_to_what_had_it(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    let page = rig.page.read_with(rig.cx, |page, _| page.focus.clone());
    rig.cx.update(|window, _| window.focus(&page));
    rig.open();
    assert!(rig.has_keyboard());
    tap("escape", rig.cx);
    assert!(rig.cx.update(|window, _| page.is_focused(window)));
}

#[gpui::test]
fn a_closed_console_leaves_the_keyboard_where_someone_took_it(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    let page = rig.page.read_with(rig.cx, |page, _| page.focus.clone());
    rig.open();
    rig.cx.update(|window, _| window.focus(&page));
    let close = |model: &mut AppModel, cx: &mut Context<AppModel>| model.toggle_console(cx);
    rig.app.update(rig.cx, close);
    rig.cx.run_until_parked();
    assert!(rig.cx.update(|window, _| page.is_focused(window)));
}

#[gpui::test]
fn enter_runs_what_is_written_and_the_arrow_keys_bring_it_back(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    for command in ["clear", "help"] {
        rig.write(command);
        tap("enter", rig.cx);
        assert_eq!(rig.written(), "");
    }
    rig.dock.read_with(rig.cx, |dock, _| {
        let asked = NewEntry::Cmd {
            text: "help".into(),
            at: NOW,
        };
        assert_eq!(dock.controller.state.entries[0].body, asked);
    });
    rig.write("li");
    for (key, wanted) in [
        ("up", "help"),
        ("up", "clear"),
        ("up", "clear"),
        ("down", "help"),
        ("down", "li"),
    ] {
        tap(key, rig.cx);
        assert_eq!(rig.written(), wanted, "{key}");
    }
}

#[gpui::test]
fn a_command_brought_back_and_changed_is_kept_like_any_other_draft(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    for command in ["clear", "help"] {
        rig.write(command);
        tap("enter", rig.cx);
    }
    tap("up", rig.cx);
    rig.write(" me");
    for (key, wanted) in [
        ("up", "help"),
        ("up", "clear"),
        ("down", "help"),
        ("down", "help me"),
    ] {
        tap(key, rig.cx);
        assert_eq!(rig.written(), wanted, "{key}");
    }
}

#[gpui::test]
fn a_core_without_a_console_leaves_the_line_in_the_prompt(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    let before = rig.count();
    rig.dock.update(rig.cx, |dock, _| {
        dock.controller.state.support = Support::Unsupported;
    });
    rig.write("list");
    tap("enter", rig.cx);
    assert_eq!((rig.written(), rig.count()), ("list".into(), before));
}

#[gpui::test]
fn another_host_never_gets_what_was_written_for_the_one_before(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    rig.write("arrow remove");
    let switch = |model: &AppModel, _: &gpui::App| {
        let connections = &model.services.connections;
        connections.set_from_event(connections.snapshot().connections, "mock-home-lab");
    };
    rig.app.read_with(rig.cx, switch);
    rig.cx.run_until_parked();
    assert_eq!(rig.written(), "");
    tap("up", rig.cx);
    assert_eq!(rig.written(), "");
    assert!(rig.has_keyboard());
}

#[gpui::test]
fn tab_completes_a_command_and_keeps_the_keyboard(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    let table = vec![ConsoleCommand {
        path: vec!["install".into()],
        short: String::new(),
        usage: String::new(),
    }];
    rig.dock.update(rig.cx, |dock, _| {
        dock.controller.state.set_commands(table);
    });
    for (typed, wanted) in [("ins", "install "), ("x", "install x")] {
        rig.write(typed);
        tap("tab", rig.cx);
        assert_eq!(rig.written(), wanted);
        assert!(rig.has_keyboard());
    }
}

#[gpui::test]
fn ctrl_c_ends_what_runs_and_says_nothing_when_nothing_does(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    let before = rig.count();
    tap(CANCEL, rig.cx);
    assert_eq!(rig.count(), before);
    rig.dock.update(rig.cx, |dock, cx| {
        let started = dock.controller.submit("list", 0).unwrap();
        let line = "list".into();
        assert_eq!(started, [ConsoleEffect::StartExec { run: 0, line }]);
        cx.notify();
    });
    tap(CANCEL, rig.cx);
    let cancelled = NewEntry::Note {
        tone: Tone::Info,
        note: Note::Cancelled,
    };
    assert_eq!(rig.newest(), cancelled);
    let cancelled_again =
        |dock: &mut ConsoleDock, _: &mut Context<ConsoleDock>| dock.controller.cancel_running();
    assert_eq!(rig.dock.update(rig.cx, cancelled_again), []);
}

#[gpui::test]
fn an_arrow_key_with_nowhere_to_go_leaves_the_caret_where_it_is(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    rig.write("list");
    tap("enter", rig.cx);
    for (keys, line, wanted) in [("up", "", "list"), ("down", "ab", "ab")] {
        rig.write(line);
        tap(keys, rig.cx);
        assert_eq!(rig.written(), wanted);
        tap("home", rig.cx);
        tap(keys, rig.cx);
        rig.write("x");
        assert_eq!(rig.written(), format!("x{wanted}"));
        tap(SELECT_ALL, rig.cx);
        tap("backspace", rig.cx);
    }
}
