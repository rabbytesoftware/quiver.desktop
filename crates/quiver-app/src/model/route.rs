use quiver_state::search::{AppInField, SearchPath};
use quiver_state::settings::SettingsTab;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum Route {
    #[default]
    Home,
    Recommended,
    Search {
        query: String,
    },
    Extensions {
        app: AppInField,
        words: String,
    },
    Downloads,
    Library,
    Collections,
    Collection {
        id: String,
    },
    Arrow {
        namespace: String,
    },
    Settings {
        tab: SettingsTab,
    },
}

impl Route {
    pub fn arrow(namespace: impl Into<String>) -> Self {
        Self::Arrow {
            namespace: namespace.into(),
        }
    }

    pub fn results(path: SearchPath) -> Self {
        match path.app {
            Some(app) => Self::Extensions {
                app,
                words: path.words,
            },
            None => Self::Search { query: path.words },
        }
    }

    pub fn path(&self) -> String {
        match self {
            Self::Home => "/".into(),
            Self::Recommended => "/recommended".into(),
            Self::Search { .. } | Self::Extensions { .. } => "/search".into(),
            Self::Downloads => "/downloads".into(),
            Self::Library => "/library".into(),
            Self::Collections => "/collections".into(),
            Self::Collection { id } => format!("/collections/{id}"),
            Self::Arrow { namespace } => format!("/arrow/{namespace}"),
            Self::Settings {
                tab: SettingsTab::General,
            } => "/settings".into(),
            Self::Settings {
                tab: SettingsTab::Appearance,
            } => "/settings/appearance".into(),
            Self::Settings {
                tab: SettingsTab::Remote,
            } => "/settings/remote".into(),
            Self::Settings {
                tab: SettingsTab::Engine,
            } => "/settings/engine".into(),
            Self::Settings {
                tab: SettingsTab::Developer,
            } => "/settings/developer".into(),
        }
    }
    pub fn screen(&self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Recommended => "recommended",
            Self::Search { .. } | Self::Extensions { .. } => "search",
            Self::Downloads => "downloads",
            Self::Library => "library",
            Self::Collections => "collections",
            Self::Collection { .. } => "collection",
            Self::Arrow { .. } => "arrow",
            Self::Settings { .. } => "settings",
        }
    }
    pub fn is_on_the_page_of(
        &self,
        shown: &Self,
    ) -> bool {
        let both_settings = matches!(
            (self, shown),
            (Self::Settings { .. }, Self::Settings { .. })
        );
        self == shown || both_settings
    }

    pub fn is_results(&self) -> bool {
        matches!(self, Self::Search { .. } | Self::Extensions { .. })
    }

    pub fn arrow_namespace(&self) -> Option<&str> {
        match self {
            Self::Arrow { namespace } => Some(namespace),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quiver_state::sidebar::{active_destination, Destination};

    #[test]
    fn pages_that_hang_off_home_keep_home_lit() {
        for route in [
            Route::Home,
            Route::Library,
            Route::Collections,
            Route::Recommended,
        ] {
            assert_eq!(active_destination(&route.path()), Some(Destination::Home));
        }
        let remote = Route::Settings {
            tab: SettingsTab::Remote,
        };
        assert_eq!(
            active_destination(&remote.path()),
            Some(Destination::Remote)
        );
    }

    #[test]
    fn an_arrow_page_lights_no_tab_but_names_its_arrow() {
        let route = Route::arrow("github.com/a/b");
        assert_eq!(active_destination(&route.path()), None);
        assert_eq!(route.arrow_namespace(), Some("github.com/a/b"));
    }
}
