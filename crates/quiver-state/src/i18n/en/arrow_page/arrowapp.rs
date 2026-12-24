use crate::i18n::message::{Key, Message};

pub const RELOAD: Key = Key::new("arrowApp.reload");
pub const STOP: Key = Key::new("arrowApp.stop");
pub const DETAILS: Key = Key::new("arrowApp.details");
pub const STARTING: Key = Key::new("arrowApp.starting");
pub const RUNNING: Key = Key::new("arrowApp.running");
pub const WINDOW_FAILED: Key = Key::new("arrowApp.windowFailed");
pub const DIALOG_AGREE: Key = Key::new("arrowApp.dialogAgree");
pub const DIALOG_CANCEL: Key = Key::new("arrowApp.dialogCancel");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (RELOAD, Message::Text("Reload")),
    (STOP, Message::Text("Stop")),
    (DETAILS, Message::Text("Details")),
    (STARTING, Message::Text("Starting...")),
    (RUNNING, Message::Text("Running")),
    (
        WINDOW_FAILED,
        Message::Text("Couldn't open the window of {name}"),
    ),
    (DIALOG_AGREE, Message::Text("OK")),
    (DIALOG_CANCEL, Message::Text("Cancel")),
];
