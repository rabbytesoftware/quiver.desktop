use crate::i18n::message::{Key, Message};

pub const NAME: Key = Key::new("locale.name");

pub(super) const MESSAGES: &[(Key, Message)] = &[(NAME, Message::Text("English"))];
