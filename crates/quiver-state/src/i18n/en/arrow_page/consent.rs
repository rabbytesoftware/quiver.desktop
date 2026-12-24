use crate::i18n::message::{Key, Message};

pub const TITLE: Key = Key::new("consent.title");
pub const INTERNET: Key = Key::new("consent.internet");
pub const CANCEL: Key = Key::new("consent.cancel");
pub const TAKE_BACK: Key = Key::new("consent.takeBack");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (TITLE, Message::Text("{method} {arrow}")),
    (INTERNET, Message::Text("Open to the internet")),
    (CANCEL, Message::Text("Cancel")),
    (TAKE_BACK, Message::Text("Ask again")),
];
