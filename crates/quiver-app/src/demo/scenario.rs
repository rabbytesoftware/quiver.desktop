use gpui::Global;
use quiver_state::i18n::en::mock as keys;
use quiver_state::i18n::Key;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scenario {
    #[default]
    Normal,
    Extreme,
    Empty,
}

impl Global for Scenario {}

impl Scenario {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Extreme, Self::Empty];

    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Extreme => "extreme",
            Self::Empty => "empty",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|scenario| scenario.name() == name)
    }

    pub fn label(self) -> Key {
        match self {
            Self::Normal => keys::SCENARIO_NORMAL,
            Self::Extreme => keys::SCENARIO_EXTREME,
            Self::Empty => keys::SCENARIO_EMPTY,
        }
    }
}
