use std::ops::Range;

use super::time_of_day::{time_of_day, time_written};
use super::words::parts_of;
use super::{PartTone, RowLook, RowPart};
use crate::console::entries::{NewEntry, Stream, Tone};
use crate::console::frames::{LogField, LogLevel, LogRecord};
use crate::i18n::en::console;
use crate::i18n::Translator;

const BLANK: &str = " ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleRow {
    pub time: String,
    pub chip: String,
    pub source: String,
    pub parts: Vec<RowPart>,
    pub look: RowLook,
}

impl ConsoleRow {
    pub fn of(
        entry: &NewEntry,
        offset_ms: fn(i64) -> i64,
        translator: &Translator,
    ) -> Self {
        match entry {
            NewEntry::Log(record) => Self::of_log(record, offset_ms),
            NewEntry::Cmd { text, at } => Self {
                time: time_of_day(*at, offset_ms),
                chip: translator.t(console::CHIP_RUN),
                source: translator.t(console::SOURCE_YOU),
                parts: parts_of(text),
                look: RowLook::Command,
            },
            NewEntry::Raw(text) => Self::said(text, RowLook::Plain),
            NewEntry::Out { stream, text } => Self::said(text, look_of_stream(*stream)),
            NewEntry::Note { tone, note } => {
                Self::said(&note.text(translator), look_of_tone(*tone))
            }
        }
    }

    pub fn text(&self) -> String {
        self.laid_out().0
    }

    pub(super) fn laid_out(&self) -> (String, Vec<Range<usize>>) {
        let message: String = self.parts.iter().map(|part| part.text.as_str()).collect();
        let mut text = String::new();
        let mut pieces = Vec::new();
        for cell in [&self.time, &self.chip, &self.source, &message] {
            let needs_a_blank = !text.is_empty() && !cell.is_empty();
            if needs_a_blank {
                text.push_str(BLANK);
            }
            pieces.push(text.len()..text.len() + cell.len());
            text.push_str(cell);
        }
        (text, pieces)
    }

    fn of_log(
        record: &LogRecord,
        offset_ms: fn(i64) -> i64,
    ) -> Self {
        let mut parts = parts_of(&record.msg);
        parts.extend(record.fields.iter().flat_map(field_parts));
        Self {
            time: time_written(&record.iso, offset_ms),
            chip: record.level.name().to_uppercase(),
            source: record.component.clone(),
            parts,
            look: look_of_level(record.level),
        }
    }

    fn said(
        text: &str,
        look: RowLook,
    ) -> Self {
        Self {
            time: String::new(),
            chip: String::new(),
            source: String::new(),
            parts: parts_of(text),
            look,
        }
    }
}

fn field_parts(field: &LogField) -> [RowPart; 2] {
    [
        RowPart::new(format!(" {}=", field.key), PartTone::Quiet),
        RowPart::new(field.text(), PartTone::Value),
    ]
}

fn look_of_level(level: LogLevel) -> RowLook {
    match level {
        LogLevel::Debug | LogLevel::Info => RowLook::Plain,
        LogLevel::Warn => RowLook::Warning,
        LogLevel::Error => RowLook::Error,
    }
}

fn look_of_stream(stream: Stream) -> RowLook {
    match stream {
        Stream::Stdout => RowLook::Plain,
        Stream::Stderr => RowLook::Error,
    }
}

fn look_of_tone(tone: Tone) -> RowLook {
    match tone {
        Tone::Info | Tone::Ok => RowLook::Plain,
        Tone::Error => RowLook::Error,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::console::entries::Note;

    fn log(level: LogLevel) -> NewEntry {
        NewEntry::Log(LogRecord {
            seq: 1,
            iso: "2026-10-04T14:02:14.390Z".into(),
            level,
            component: "release".into(),
            msg: "lookup slow".into(),
            fields: vec![LogField {
                key: "took".into(),
                value: json!("1.8 s"),
            }],
        })
    }

    fn row(entry: &NewEntry) -> ConsoleRow {
        ConsoleRow::of(entry, |_| 0, &Translator::default())
    }

    #[test]
    fn a_log_line_has_its_time_level_source_message_and_fields() {
        let row = row(&log(LogLevel::Warn));
        assert_eq!(
            row,
            ConsoleRow {
                time: "14:02:14".into(),
                chip: "WARN".into(),
                source: "release".into(),
                parts: vec![
                    RowPart::new("lookup slow", PartTone::Plain),
                    RowPart::new(" took=", PartTone::Quiet),
                    RowPart::new("1.8 s", PartTone::Value),
                ],
                look: RowLook::Warning,
            }
        );
        assert_eq!(row.text(), "14:02:14 WARN release lookup slow took=1.8 s");
    }

    #[test]
    fn each_kind_of_line_has_its_words_and_its_look() {
        let out = |stream| NewEntry::Out {
            stream,
            text: "said".into(),
        };
        let note = |tone| NewEntry::Note {
            tone,
            note: Note::Cancelled,
        };
        let command = NewEntry::Cmd {
            text: "list".into(),
            at: 0,
        };
        let of_log = "release lookup slow took=1.8 s";
        for (entry, text, look) in [
            (
                log(LogLevel::Debug),
                format!("14:02:14 DEBUG {of_log}"),
                RowLook::Plain,
            ),
            (
                log(LogLevel::Info),
                format!("14:02:14 INFO {of_log}"),
                RowLook::Plain,
            ),
            (
                log(LogLevel::Error),
                format!("14:02:14 ERROR {of_log}"),
                RowLook::Error,
            ),
            (command, "00:00:00 RUN you list".into(), RowLook::Command),
            (NewEntry::Raw("odd".into()), "odd".into(), RowLook::Plain),
            (out(Stream::Stdout), "said".into(), RowLook::Plain),
            (out(Stream::Stderr), "said".into(), RowLook::Error),
            (note(Tone::Info), "Cancelled".into(), RowLook::Plain),
            (note(Tone::Ok), "Cancelled".into(), RowLook::Plain),
            (note(Tone::Error), "Cancelled".into(), RowLook::Error),
        ] {
            let row = row(&entry);
            assert_eq!((row.text(), row.look), (text, look), "{entry:?}");
        }
    }
}
