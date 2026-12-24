#[derive(Debug, Clone, Copy)]
pub struct Radius;

impl Radius {
    pub const BADGE: f32 = 2.0;
    pub const CONTROL: f32 = 3.0;
    pub const POPOVER: f32 = 6.0;
    pub const ROW: f32 = 10.0;
    pub const FIELD: f32 = 12.0;
    pub const PANE: f32 = 14.0;
}

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub sidebar: f32,
    pub row: f32,
    pub icon: f32,
    pub spacing: f32,
}

pub const LAYOUT: Layout = Layout {
    sidebar: 294.0,
    row: 36.0,
    icon: 18.0,
    spacing: 4.0,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontFamily {
    Sans,
    Display,
    Mono,
}

impl FontFamily {
    pub const fn family(self) -> &'static str {
        match self {
            FontFamily::Sans => "Inter",
            FontFamily::Display => "Space Grotesk",
            FontFamily::Mono => "JetBrains Mono",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TypeScale;

impl TypeScale {
    pub const BODY: f32 = 13.0;
    pub const ROOT: f32 = 16.0;
}
