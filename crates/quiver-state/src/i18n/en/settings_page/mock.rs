use crate::i18n::message::{Key, Message};

pub const BADGE: Key = Key::new("mock.badge");
pub const STATUS: Key = Key::new("mock.status");
pub const TURN_OFF: Key = Key::new("mock.turnOff");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (BADGE, Message::Text("Mock")),
    (
        STATUS,
        Message::Text("{scenario} · no daemon is being contacted"),
    ),
    (TURN_OFF, Message::Text("Turn off")),
];
