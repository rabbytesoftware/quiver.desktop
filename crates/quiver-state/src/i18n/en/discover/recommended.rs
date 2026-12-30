use crate::i18n::message::{Key, Message};

pub const EMPTY: Key = Key::new("recommended.empty");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] =
    &[(EMPTY, Message::Text("No recommendations right now."))];
