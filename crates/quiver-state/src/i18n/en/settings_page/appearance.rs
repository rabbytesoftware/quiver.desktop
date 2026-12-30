use crate::i18n::message::{Key, Message};

pub const THEME_TITLE: Key = Key::new("settings.appearance.theme.title");
pub const COLOR_THEME: Key = Key::new("settings.appearance.theme.label");
pub const AUTO: Key = Key::new("settings.appearance.theme.auto");
pub const MANUAL: Key = Key::new("settings.appearance.theme.manual");
pub const PRESETS: Key = Key::new("settings.appearance.theme.presets");
pub const STRENGTH: Key = Key::new("settings.appearance.theme.strength");
pub const TEXTURE: Key = Key::new("settings.appearance.theme.texture");
pub const FOLLOW_SYSTEM: Key = Key::new("settings.appearance.theme.followSystem");
pub const LIGHT: Key = Key::new("settings.appearance.theme.light");
pub const DARK: Key = Key::new("settings.appearance.theme.dark");
pub const ADD_COLOR: Key = Key::new("settings.appearance.theme.addColor");
pub const REMOVE_COLOR: Key = Key::new("settings.appearance.theme.removeColor");
pub const CHANGE_HARMONY: Key = Key::new("settings.appearance.theme.changeHarmony");
pub const PREVIOUS_PRESETS: Key = Key::new("settings.appearance.theme.previousPresets");
pub const MORE_PRESETS: Key = Key::new("settings.appearance.theme.morePresets");
pub const LAYOUT_TITLE: Key = Key::new("settings.appearance.layout.title");
pub const SIDEBAR_SIDE: Key = Key::new("settings.appearance.sidebar.label");
pub const SIDEBAR_SIDE_DESCRIPTION: Key = Key::new("settings.appearance.sidebar.description");
pub const LEFT: Key = Key::new("settings.appearance.sidebar.left");
pub const RIGHT: Key = Key::new("settings.appearance.sidebar.right");

pub const MESSAGES: &[(Key, Message)] = &[
    (THEME_TITLE, Message::Text("Theme")),
    (COLOR_THEME, Message::Text("Color theme")),
    (AUTO, Message::Text("Auto")),
    (MANUAL, Message::Text("Manual")),
    (PRESETS, Message::Text("Presets")),
    (STRENGTH, Message::Text("Strength")),
    (TEXTURE, Message::Text("Texture")),
    (
        FOLLOW_SYSTEM,
        Message::Text("Follow the system's light or dark"),
    ),
    (LIGHT, Message::Text("Light")),
    (DARK, Message::Text("Dark")),
    (ADD_COLOR, Message::Text("Add a color")),
    (REMOVE_COLOR, Message::Text("Remove a color")),
    (CHANGE_HARMONY, Message::Text("Change the harmony")),
    (PREVIOUS_PRESETS, Message::Text("Previous presets")),
    (MORE_PRESETS, Message::Text("More presets")),
    (LAYOUT_TITLE, Message::Text("Layout")),
    (SIDEBAR_SIDE, Message::Text("Sidebar side")),
    (
        SIDEBAR_SIDE_DESCRIPTION,
        Message::Text("Which side the sidebar appears on"),
    ),
    (LEFT, Message::Text("Left")),
    (RIGHT, Message::Text("Right")),
];
