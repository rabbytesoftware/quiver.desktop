mod app_in_field;
mod path_step;
mod search_ask;

use super::resolve::{looks_like_namespace, NamespaceTarget};
use crate::i18n::{en::search as text, Key};
use crate::namespace::bare_namespace;

pub use app_in_field::AppInField;
pub use path_step::PathStep;
pub use search_ask::SearchAsk;

pub const LOCAL_DEBOUNCE_MS: u64 = 150;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchPath {
    pub app: Option<AppInField>,
    pub words: String,
}

impl SearchPath {
    pub fn everything(words: &str) -> Self {
        Self {
            app: None,
            words: words.to_owned(),
        }
    }

    pub fn in_app(
        app: AppInField,
        words: &str,
    ) -> Self {
        Self {
            app: Some(app),
            words: words.to_owned(),
        }
    }

    pub fn placeholder(&self) -> Option<Key> {
        match self.app {
            Some(_) => None,
            None => Some(text::PLACEHOLDER),
        }
    }

    pub fn ask(&self) -> SearchAsk {
        SearchAsk {
            words: self.words.clone(),
            extends: self
                .app
                .as_ref()
                .map(|app| bare_namespace(&app.namespace).to_owned()),
        }
    }

    pub fn offers_apps(&self) -> bool {
        self.app.is_none()
    }

    pub fn names_a_place(&self) -> bool {
        self.app.is_none() && looks_like_namespace(&self.words)
    }

    pub fn on_another_page(&self) -> Self {
        match self.app {
            Some(_) => Self::default(),
            None => self.clone(),
        }
    }

    pub fn after_typing(
        &self,
        words: &str,
    ) -> PathStep {
        let next = Self {
            words: words.to_owned(),
            ..self.clone()
        };
        if next.asks_for_something() {
            return PathStep::Results(next);
        }
        PathStep::Stay
    }

    pub fn after_backspace_at_start(&self) -> PathStep {
        match self.app {
            Some(_) if self.words.is_empty() => PathStep::Discover,
            _ => PathStep::Stay,
        }
    }

    pub fn after_clear(&self) -> PathStep {
        match self.words.as_str() {
            "" => self.after_backspace_at_start(),
            _ => self.after_typing(""),
        }
    }

    pub fn after_enter(
        &self,
        place: Option<NamespaceTarget>,
    ) -> PathStep {
        match place {
            Some(place) if self.names_a_place() => PathStep::Open(place),
            _ => self.after_typing(&self.words),
        }
    }

    fn asks_for_something(&self) -> bool {
        self.app.is_some() || !self.words.trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::super::resolve::TargetKind;
    use super::*;

    fn crowbar() -> AppInField {
        AppInField {
            namespace: "github.com/char2cs/crowbar@stable".into(),
            name: "Crowbar".into(),
            icon: None,
            accepts: vec![],
        }
    }

    fn in_crowbar(words: &str) -> SearchPath {
        SearchPath::in_app(crowbar(), words)
    }

    #[test]
    fn typing_searches_where_the_field_is() {
        for (path, words, expected) in [
            (
                SearchPath::default(),
                "git",
                PathStep::Results(SearchPath::everything("git")),
            ),
            (in_crowbar(""), "git", PathStep::Results(in_crowbar("git"))),
            (in_crowbar("git"), "", PathStep::Results(in_crowbar(""))),
        ] {
            assert_eq!(path.after_typing(words), expected, "{path:?}");
        }
    }

    #[test]
    fn only_a_general_search_offers_the_apps_its_answers_are_for() {
        assert!(SearchPath::everything("git").offers_apps());
        assert!(!in_crowbar("git").offers_apps());
    }

    #[test]
    fn emptying_a_general_search_stays_on_its_page() {
        let general = SearchPath::everything("git");
        for words in ["", " "] {
            assert_eq!(general.after_typing(words), PathStep::Stay, "{words:?}");
        }
        assert_eq!(general.after_clear(), PathStep::Stay);
        assert_eq!(SearchPath::default().after_clear(), PathStep::Stay);
        assert_eq!(SearchPath::default().after_enter(None), PathStep::Stay);
    }

    #[test]
    fn backspace_leaves_an_app_only_when_there_are_no_words() {
        for (path, expected) in [
            (in_crowbar(""), PathStep::Discover),
            (in_crowbar("git"), PathStep::Stay),
            (SearchPath::everything("git"), PathStep::Stay),
            (SearchPath::default(), PathStep::Stay),
        ] {
            assert_eq!(path.after_backspace_at_start(), expected, "{path:?}");
        }
    }

    #[test]
    fn clearing_empties_the_words_before_it_leaves_the_app() {
        for (path, expected) in [
            (in_crowbar("git"), PathStep::Results(in_crowbar(""))),
            (in_crowbar(""), PathStep::Discover),
        ] {
            assert_eq!(path.after_clear(), expected, "{path:?}");
        }
    }

    #[test]
    fn enter_opens_a_place_that_was_named_and_exists() {
        let place = NamespaceTarget {
            kind: TargetKind::Arrow,
            namespace: "github.com/a/b".into(),
        };
        let named = SearchPath::everything("github.com/a/b");
        for (path, found, expected) in [
            (&named, Some(&place), PathStep::Open(place.clone())),
            (&named, None, PathStep::Results(named.clone())),
            (
                &in_crowbar("github.com/a/b"),
                Some(&place),
                PathStep::Results(in_crowbar("github.com/a/b")),
            ),
        ] {
            assert_eq!(path.after_enter(found.cloned()), expected);
        }
    }

    #[test]
    fn the_app_is_asked_about_without_its_version() {
        for (path, extends) in [
            (in_crowbar("git"), Some("github.com/char2cs/crowbar")),
            (SearchPath::everything("git"), None),
        ] {
            assert_eq!(
                path.ask(),
                SearchAsk {
                    words: "git".into(),
                    extends: extends.map(str::to_owned),
                }
            );
        }
    }

    #[test]
    fn the_app_takes_the_place_of_the_placeholder() {
        assert_eq!(in_crowbar("").placeholder(), None);
        assert_eq!(SearchPath::default().placeholder(), Some(text::PLACEHOLDER));
    }

    #[test]
    fn leaving_an_apps_page_clears_the_words_and_a_general_search_keeps_them() {
        for (path, expected) in [
            (in_crowbar("git"), SearchPath::default()),
            (in_crowbar(""), SearchPath::default()),
            (SearchPath::everything("git"), SearchPath::everything("git")),
        ] {
            assert_eq!(path.on_another_page(), expected, "{path:?}");
        }
    }
}
