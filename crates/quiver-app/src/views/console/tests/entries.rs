use gpui::TestAppContext;
use quiver_state::console::{
    ConsoleEffect, LogField, LogLevel, LogRecord, NewEntry, Note, Stream, Tone,
};

use super::rig::Rig;
use crate::shell::testing::tap;
use crate::views::console::copying::LINE_END;

pub(super) const HEAD: f32 = 1.0;
pub(super) const MESSAGE: f32 = 246.0;
pub(super) const END: f32 = 890.0;
pub(super) const COPY: &str = "secondary-c";
pub(super) const CANCEL: &str = "ctrl-c";
pub(super) const SELECT_ALL: &str = "secondary-a";

pub(super) fn out(text: impl Into<String>) -> NewEntry {
    NewEntry::Out {
        stream: Stream::Stdout,
        text: text.into(),
    }
}

pub(super) fn numbered(lines: std::ops::Range<usize>) -> Vec<NewEntry> {
    lines.map(|line| out(format!("line {line}"))).collect()
}

pub(super) fn record(msg: &str) -> NewEntry {
    NewEntry::Log(LogRecord {
        seq: 1,
        iso: "then".into(),
        level: LogLevel::Info,
        component: "arrow".into(),
        msg: msg.into(),
        fields: Vec::new(),
    })
}

pub(super) fn field(key: u32) -> LogField {
    LogField {
        key: key.to_string(),
        value: key.into(),
    }
}

pub(super) fn with_only(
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

pub(super) fn cancelled() -> NewEntry {
    NewEntry::Note {
        tone: Tone::Info,
        note: Note::Cancelled,
    }
}

pub(super) fn run_a_command(rig: &mut Rig) {
    rig.dock.update(rig.cx, |dock, cx| {
        let started = dock.controller.submit("list", 0).unwrap();
        let line = "list".into();
        assert_eq!(started, [ConsoleEffect::StartExec { run: 0, line }]);
        cx.notify();
    });
    rig.cx.run_until_parked();
}

pub(super) fn with_line_ends(text: &str) -> String {
    text.replace('\n', LINE_END)
}

pub(super) fn copy_of(rig: &mut Rig) -> Option<String> {
    tap(COPY, rig.cx);
    rig.copied()
}
