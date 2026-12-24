use crate::i18n::message::{Key, Message};

pub const WHAT_IT_DOES: Key = Key::new("arrowInspect.whatItDoes");
pub const MANIFEST: Key = Key::new("arrowInspect.manifest");
pub const ON_INSTALL: Key = Key::new("arrowInspect.onInstall");
pub const ON_UPDATE: Key = Key::new("arrowInspect.onUpdate");
pub const ON_START: Key = Key::new("arrowInspect.onStart");
pub const ON_STOP: Key = Key::new("arrowInspect.onStop");
pub const ON_UNINSTALL: Key = Key::new("arrowInspect.onUninstall");
pub const WHILE_RUNNING: Key = Key::new("arrowInspect.whileRunning");
pub const EXTRA: Key = Key::new("arrowInspect.extra");
pub const AVAILABLE: Key = Key::new("arrowInspect.available");
pub const OR: Key = Key::new("arrowInspect.or");
pub const NEEDS_ADMIN: Key = Key::new("arrowInspect.needsAdmin");
pub const USES_PORT: Key = Key::new("arrowInspect.usesPort");
pub const REQUIRED: Key = Key::new("arrowInspect.required");
pub const OPTIONAL: Key = Key::new("arrowInspect.optional");
pub const LICENSE: Key = Key::new("arrowInspect.license");
pub const NO_LICENSE: Key = Key::new("arrowInspect.noLicense");
pub const WRITTEN: Key = Key::new("arrowInspect.written");
pub const MADE: Key = Key::new("arrowInspect.made");
pub const COMMIT: Key = Key::new("arrowInspect.commit");
pub const NOT_INSTALLED: Key = Key::new("arrowInspect.notInstalled");
pub const THIS_ONE: Key = Key::new("arrowInspect.thisOne");

pub(in crate::i18n::en) const MESSAGES: &[(Key, Message)] = &[
    (WHAT_IT_DOES, Message::Text("What it does")),
    (MANIFEST, Message::Text("Manifest")),
    (ON_INSTALL, Message::Text("When you install it")),
    (ON_UPDATE, Message::Text("When you update it")),
    (ON_START, Message::Text("When you start it")),
    (ON_STOP, Message::Text("When you stop it")),
    (ON_UNINSTALL, Message::Text("When you uninstall it")),
    (WHILE_RUNNING, Message::Text("While it runs")),
    (EXTRA, Message::Text("extra action")),
    (AVAILABLE, Message::Text("Available when {states}")),
    (OR, Message::Text(" or ")),
    (NEEDS_ADMIN, Message::Text("Needs admin")),
    (USES_PORT, Message::Text("Uses port {number} ({protocol})")),
    (REQUIRED, Message::Text("{name}, required")),
    (OPTIONAL, Message::Text("{name}, optional")),
    (LICENSE, Message::Text("{license} license")),
    (NO_LICENSE, Message::Text("No license declared")),
    (WRITTEN, Message::Text("Written by its repository")),
    (MADE, Message::Text("Made by Quiver from its releases")),
    (COMMIT, Message::Text("Commit {commit}")),
    (NOT_INSTALLED, Message::Text("Not installed")),
    (THIS_ONE, Message::Text("{platform} (this {machine})")),
];
