use super::{detect, Locale, LOCALES};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LocalePreference {
    #[default]
    System,
    Pinned(Locale),
}

impl LocalePreference {
    pub fn as_stored(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Pinned(locale) => locale.tag(),
        }
    }

    pub fn resolve(
        self,
        detected: Locale,
        forced: Option<&str>,
    ) -> Locale {
        if let Some(locale) = detect::locale_forced(forced) {
            return locale;
        }
        match self {
            Self::System => detected,
            Self::Pinned(locale) => locale,
        }
    }
}

pub fn normalise_preference(value: Option<&str>) -> LocalePreference {
    match value {
        Some("system") | None => LocalePreference::System,
        Some(tag) => LOCALES
            .iter()
            .copied()
            .find(|l| l.tag() == tag)
            .map_or(LocalePreference::System, LocalePreference::Pinned),
    }
}
