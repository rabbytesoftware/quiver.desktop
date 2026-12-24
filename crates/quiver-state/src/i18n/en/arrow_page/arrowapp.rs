use crate::i18n::message::{Key, Message};

pub const STOP: Key = Key::new("arrowApp.stop");
pub const DETAILS: Key = Key::new("arrowApp.details");
pub const WINDOW_FAILED: Key = Key::new("arrowApp.windowFailed");
pub const NOT_SAVED: Key = Key::new("arrowApp.notSaved");
pub const A_FILE_NOT_SAVED: Key = Key::new("arrowApp.aFileNotSaved");
pub const DIALOG_AGREE: Key = Key::new("arrowApp.dialogAgree");
pub const DIALOG_CANCEL: Key = Key::new("arrowApp.dialogCancel");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (STOP, Message::Text("Stop")),
    (DETAILS, Message::Text("Details")),
    (
        WINDOW_FAILED,
        Message::Text("Couldn't open the window of {name}"),
    ),
    (NOT_SAVED, Message::Text("Couldn't save {name}")),
    (A_FILE_NOT_SAVED, Message::Text("Couldn't save a file")),
    (DIALOG_AGREE, Message::Text("OK")),
    (DIALOG_CANCEL, Message::Text("Cancel")),
];
