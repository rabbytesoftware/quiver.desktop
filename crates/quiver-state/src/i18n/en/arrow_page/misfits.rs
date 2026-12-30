use crate::i18n::message::{Key, Message};

pub const OTHER_PARENT: Key = Key::new("misfit.otherParent");
pub const UNKNOWN_TYPE: Key = Key::new("misfit.unknownType");
pub const VARIABLES: Key = Key::new("misfit.variables");
pub const PORTS: Key = Key::new("misfit.ports");
pub const DEPENDENCIES: Key = Key::new("misfit.dependencies");
pub const COMMANDS: Key = Key::new("misfit.commands");
pub const EXTENSIONS: Key = Key::new("misfit.extensions");
pub const METHOD: Key = Key::new("misfit.method");
pub const STEP: Key = Key::new("misfit.step");
pub const ELEVATED: Key = Key::new("misfit.elevated");
pub const INTERFACE: Key = Key::new("misfit.interface");
pub const OUTSIDE: Key = Key::new("misfit.outside");
pub const RELEASE: Key = Key::new("misfit.release");
pub const PLACE: Key = Key::new("misfit.place");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (OTHER_PARENT, Message::Text("it extends another arrow")),
    (UNKNOWN_TYPE, Message::Text("its type is unknown there")),
    (VARIABLES, Message::Text("it has variables")),
    (PORTS, Message::Text("it has ports")),
    (DEPENDENCIES, Message::Text("it has dependencies")),
    (COMMANDS, Message::Text("it adds apps or commands")),
    (EXTENSIONS, Message::Text("it has extensions of its own")),
    (METHOD, Message::Text("a method isn't allowed")),
    (STEP, Message::Text("a step isn't allowed")),
    (ELEVATED, Message::Text("a step needs administrator rights")),
    (INTERFACE, Message::Text("it has an interface")),
    (OUTSIDE, Message::Text("a path is outside its folder")),
    (
        RELEASE,
        Message::Text("its version has characters that aren't allowed"),
    ),
    (PLACE, Message::Text("{line} ({place})")),
];
