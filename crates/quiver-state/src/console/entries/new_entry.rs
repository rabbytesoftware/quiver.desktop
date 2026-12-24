use super::{Note, Stream, Tone};
use crate::console::frames::LogRecord;

#[derive(Clone, PartialEq, Debug)]
pub enum NewEntry {
    Log(LogRecord),
    Raw(String),
    Cmd { text: String, at: i64 },
    Out { stream: Stream, text: String },
    Note { tone: Tone, note: Note },
}
