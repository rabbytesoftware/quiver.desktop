use crate::i18n::message::{Key, Message};

pub const CHIP_RUN: Key = Key::new("console.chip.run");
pub const SOURCE_YOU: Key = Key::new("console.source.you");
pub const PROMPT_PLACEHOLDER: Key = Key::new("console.prompt.placeholder");
pub const STREAM_RECONNECTING: Key = Key::new("console.stream.reconnecting");
pub const UNSUPPORTED: Key = Key::new("console.unsupported");
pub const NOTE_RESTARTED: Key = Key::new("console.note.restarted");
pub const NOTE_CANCELLED: Key = Key::new("console.note.cancelled");
pub const NOTE_EXIT: Key = Key::new("console.note.exit");
pub const NOTE_EXIT_WITH_ERROR: Key = Key::new("console.note.exitWithError");
pub const NOTE_REFUSED: Key = Key::new("console.note.refused");
pub const NOTE_UNSUPPORTED: Key = Key::new("console.note.unsupported");
pub const NOTE_HELP_UNAVAILABLE: Key = Key::new("console.note.helpUnavailable");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (CHIP_RUN, Message::Text("RUN")),
    (SOURCE_YOU, Message::Text("you")),
    (
        PROMPT_PLACEHOLDER,
        Message::Text("info <arrow>, list, help"),
    ),
    (STREAM_RECONNECTING, Message::Text("Reconnecting…")),
    (
        UNSUPPORTED,
        Message::Text("This daemon has no console. Update quiver.core to use it."),
    ),
    (NOTE_RESTARTED, Message::Text("Daemon restarted")),
    (NOTE_CANCELLED, Message::Text("Cancelled")),
    (NOTE_EXIT, Message::Text("Exited with code {code}")),
    (
        NOTE_EXIT_WITH_ERROR,
        Message::Text("Exited with code {code}: {error}"),
    ),
    (NOTE_REFUSED, Message::Text("Refused ({status}): {message}")),
    (
        NOTE_UNSUPPORTED,
        Message::Text("This daemon has no console."),
    ),
    (
        NOTE_HELP_UNAVAILABLE,
        Message::Text("The command list is not available."),
    ),
];
