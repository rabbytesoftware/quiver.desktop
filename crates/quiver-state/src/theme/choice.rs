use quiver_theme::Mode;
use serde::{Deserialize, Serialize};

use super::{ManualTheme, ThemeMode};
use crate::persistence::KeyValueStore;

pub const THEME_STORAGE_KEY: &str = "quiver.theme";

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeChoice {
    pub mode: ThemeMode,
    pub manual: ManualTheme,
}

impl ThemeChoice {
    pub fn load(store: &dyn KeyValueStore) -> Self {
        let stored = store.get(THEME_STORAGE_KEY).ok().flatten();
        let read: Option<Self> = stored.and_then(|raw| serde_json::from_str(&raw).ok());
        let choice = read.unwrap_or_default();
        Self {
            manual: choice.manual.sanitized(),
            ..choice
        }
    }

    pub fn save(
        &self,
        store: &dyn KeyValueStore,
    ) -> Result<(), String> {
        let written = serde_json::to_string(self).map_err(|error| error.to_string())?;
        store.set(THEME_STORAGE_KEY, &written)
    }

    pub fn light_or_dark(
        &self,
        system: Mode,
    ) -> Mode {
        match self.mode {
            ThemeMode::Auto => system,
            ThemeMode::Manual => self.manual.scheme.resolve(system),
        }
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::{pages, SpaceTheme};

    use super::*;
    use crate::persistence::InMemoryKeyValueStore;
    use crate::theme::Scheme;

    fn made() -> ManualTheme {
        let mut look = SpaceTheme::default();
        look.field_mut().apply(&pages()[1][2]);
        look.set_opacity(0.7);
        look.texture_mut().turn_to(1.0, 0.0);
        ManualTheme {
            look,
            scheme: Scheme::Dark,
        }
    }

    #[test]
    fn the_made_theme_is_kept_while_auto_is_on() {
        let store = InMemoryKeyValueStore::new();
        let choice = ThemeChoice {
            mode: ThemeMode::Auto,
            manual: made(),
        };
        choice.save(&store).unwrap();
        assert_eq!(ThemeChoice::load(&store), choice);
        assert_eq!(choice.light_or_dark(Mode::Light), Mode::Light);
    }

    #[test]
    fn manual_has_its_own_scheme() {
        let choice = ThemeChoice {
            mode: ThemeMode::Manual,
            manual: made(),
        };
        assert_eq!(choice.light_or_dark(Mode::Light), Mode::Dark);
    }

    #[test]
    fn what_cannot_be_read_is_the_default() {
        let store = InMemoryKeyValueStore::new();
        assert_eq!(ThemeChoice::load(&store), ThemeChoice::default());
        for stored in ["dark", "{", "[]", r#"{"mode":"sepia"}"#] {
            store.set(THEME_STORAGE_KEY, stored).unwrap();
            assert_eq!(
                ThemeChoice::load(&store),
                ThemeChoice::default(),
                "{stored}"
            );
        }
    }
}
