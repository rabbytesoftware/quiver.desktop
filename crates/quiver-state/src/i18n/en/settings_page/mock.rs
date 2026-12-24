use crate::i18n::message::{Key, Message};

pub const BADGE: Key = Key::new("mock.badge");
pub const STATUS: Key = Key::new("mock.status");
pub const CHANGE: Key = Key::new("mock.change");
pub const SCENARIO_NORMAL: Key = Key::new("mock.scenario.normal");
pub const SCENARIO_EXTREME: Key = Key::new("mock.scenario.extreme");
pub const SCENARIO_EMPTY: Key = Key::new("mock.scenario.empty");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (BADGE, Message::Text("Mock")),
    (
        STATUS,
        Message::Text("{scenario} · no daemon is being contacted"),
    ),
    (CHANGE, Message::Text("Change")),
    (SCENARIO_NORMAL, Message::Text("Normal")),
    (SCENARIO_EXTREME, Message::Text("Extreme")),
    (SCENARIO_EMPTY, Message::Text("Empty")),
];
