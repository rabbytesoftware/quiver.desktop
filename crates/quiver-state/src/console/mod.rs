pub mod build_info;
mod commands;
mod console_effect;
mod controller;
mod entries;
mod escapes;
mod exec;
pub mod frames;
mod history;
mod raw_lines;
mod reading;
mod ring;
mod rows;
mod selection;
mod state;
mod stream;
mod timer_kind;
mod versions;

pub use commands::{complete_line, parse_commands, render_help, Completion, ConsoleCommand};
pub use console_effect::ConsoleEffect;
pub use controller::{ConsoleController, FLUSH_MS};
pub use entries::{ConsoleEntry, NewEntry, Note, Stream, StreamState, Support, Tone};
pub use frames::{parse_log_frame, LogField, LogFrame, LogLevel, LogRecord};
pub use history::{Direction, HistoryCursor};
pub use rows::{ConsoleRow, EntryText, PartTone, RowLook, RowPart, RowsChange, ShownRows};
pub use selection::{letter_at, selected_text, Selected, Step, TextPlace};
pub use state::{ConsoleState, BUFFER_CAP, HISTORY_CAP};
pub use timer_kind::TimerKind;
pub use versions::{
    parse_versions, supports_console, versions_answered, CoreVersions, CONSOLE_FEATURE,
};
