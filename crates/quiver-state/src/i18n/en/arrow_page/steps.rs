use crate::i18n::message::{Key, Message};

pub const RUN: Key = Key::new("arrowSteps.run");
pub const FETCH: Key = Key::new("arrowSteps.fetch");
pub const EXTRACT: Key = Key::new("arrowSteps.extract");
pub const PORTABLE: Key = Key::new("arrowSteps.portable");
pub const SIGNAL: Key = Key::new("arrowSteps.signal");
pub const DEPENDENCIES: Key = Key::new("arrowSteps.dependencies");
pub const EXPOSE: Key = Key::new("arrowSteps.expose");
pub const UNEXPOSE: Key = Key::new("arrowSteps.unexpose");
pub const OTHER: Key = Key::new("arrowSteps.other");
pub const ADDS_APP: Key = Key::new("arrowSteps.addsApp");
pub const ADDS_COMMAND: Key = Key::new("arrowSteps.addsCommand");
pub const REMOVES_ADDED: Key = Key::new("arrowSteps.removesAdded");
pub const FROM: Key = Key::new("arrowSteps.from");
pub const FROM_CHECKED: Key = Key::new("arrowSteps.fromChecked");
pub const ASKS_TO_STOP: Key = Key::new("arrowSteps.asksToStop");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (RUN, Message::Text("Runs a command.")),
    (FETCH, Message::Text("Downloads a file.")),
    (EXTRACT, Message::Text("Unpacks the downloaded archive.")),
    (
        PORTABLE,
        Message::Text("Prepares the arrow's portable files."),
    ),
    (
        SIGNAL,
        Message::Text("Sends a signal to the running process."),
    ),
    (
        DEPENDENCIES,
        Message::Text("Makes sure the arrows this one needs are installed."),
    ),
    (
        EXPOSE,
        Message::Text("Adds it to the apps and commands of the machine."),
    ),
    (
        UNEXPOSE,
        Message::Text("Takes it off the apps and commands of the machine."),
    ),
    (OTHER, Message::Text("Runs a step of this method.")),
    (ADDS_APP, Message::Text("Adds the app {name}")),
    (
        ADDS_COMMAND,
        Message::Text("Adds the command {name} to your terminal"),
    ),
    (
        REMOVES_ADDED,
        Message::Text("Removes the apps and commands it added"),
    ),
    (FROM, Message::Text("{file} from {source}")),
    (
        FROM_CHECKED,
        Message::Text("{file} from {source}, checksum verified"),
    ),
    (ASKS_TO_STOP, Message::Text("Asks it to stop ({kind})")),
];
