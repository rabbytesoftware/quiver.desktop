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
