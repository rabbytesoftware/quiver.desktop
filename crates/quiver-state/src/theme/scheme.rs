use quiver_theme::Mode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    #[default]
    System,
    Light,
    Dark,
}

impl Scheme {
    pub fn resolve(
        self,
        system: Mode,
    ) -> Mode {
        match self {
            Self::System => system,
            Self::Light => Mode::Light,
            Self::Dark => Mode::Dark,
        }
    }
}

impl From<Option<Mode>> for Scheme {
    fn from(picked: Option<Mode>) -> Self {
        match picked {
            None => Self::System,
            Some(Mode::Light) => Self::Light,
            Some(Mode::Dark) => Self::Dark,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_scheme_ignores_the_system_and_no_pick_follows_it() {
        const CASES: [(Option<Mode>, Mode, Mode); 4] = [
            (Some(Mode::Dark), Mode::Light, Mode::Dark),
            (Some(Mode::Light), Mode::Dark, Mode::Light),
            (None, Mode::Dark, Mode::Dark),
            (None, Mode::Light, Mode::Light),
        ];
        for (picked, system, wanted) in CASES {
            assert_eq!(Scheme::from(picked).resolve(system), wanted, "{picked:?}");
        }
    }
}
