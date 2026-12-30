use quiver_state::console::{LogField, LogLevel, LogRecord, NewEntry, Note, Stream, Tone};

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

pub(super) fn cancelled() -> NewEntry {
    NewEntry::Note {
        tone: Tone::Info,
        note: Note::Cancelled,
    }
}
