use crate::i18n::en::settings as text;
use crate::i18n::Key;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PortField {
    Lowest,
    Highest,
}

impl PortField {
    pub const ALL: [Self; 2] = [Self::Lowest, Self::Highest];

    pub fn key(self) -> &'static str {
        match self {
            Self::Lowest => "ephemeral_port_start",
            Self::Highest => "ephemeral_port_end",
        }
    }

    pub fn label(self) -> Key {
        match self {
            Self::Lowest => text::ENGINE_PORTS_LOWEST,
            Self::Highest => text::ENGINE_PORTS_HIGHEST,
        }
    }

    pub fn description(self) -> Key {
        match self {
            Self::Lowest => text::ENGINE_PORTS_LOWEST_DESCRIPTION,
            Self::Highest => text::ENGINE_PORTS_HIGHEST_DESCRIPTION,
        }
    }
}
