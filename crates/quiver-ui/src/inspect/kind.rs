#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Screen,
    Button,
    Input,
    Switch,
    Tab,
    MenuItem,
    Select,
    Slider,
    Dialog,
    Text,
    Other,
}

impl Kind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Screen => "screen",
            Kind::Button => "button",
            Kind::Input => "input",
            Kind::Switch => "switch",
            Kind::Tab => "tab",
            Kind::MenuItem => "menu-item",
            Kind::Select => "select",
            Kind::Slider => "slider",
            Kind::Dialog => "dialog",
            Kind::Text => "text",
            Kind::Other => "other",
        }
    }
}
