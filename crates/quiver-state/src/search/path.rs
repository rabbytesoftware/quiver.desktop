mod app_in_field;
mod page_shown;
mod path_step;
mod search_ask;

use super::resolve::{looks_like_namespace, NamespaceTarget};
use crate::i18n::{en::search as text, Key};
use crate::namespace::bare_namespace;

pub use app_in_field::AppInField;
pub use page_shown::PageShown;
pub use path_step::PathStep;
pub use search_ask::SearchAsk;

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

    pub fn names_a_place(&self) -> bool {
        self.app.is_none() && looks_like_namespace(&self.words)
    }

    pub fn away_from_results(&self) -> Self {
        Self::everything(&self.words)
    }

    pub fn after_typing(
        &self,
        words: &str,
        page: PageShown,
    ) -> PathStep {
        let next = Self {
            words: words.to_owned(),
            ..self.clone()
        };
        if next.asks_for_something() {
            return PathStep::Results(next);
        }
        match page {
            PageShown::Results => PathStep::Discover,
            PageShown::Other => PathStep::Stay,
        }
    }

    pub fn after_backspace_at_start(&self) -> PathStep {
        if self.app.is_none() {
            return PathStep::Stay;
        }
        self.away_from_results()
            .after_typing(&self.words, PageShown::Results)
    }

    pub fn after_clear(
        &self,
        page: PageShown,
    ) -> PathStep {
        if self.words.is_empty() {
            return self.after_backspace_at_start();
        }
        self.after_typing("", page)
    }

    pub fn after_enter(
        &self,
        place: Option<NamespaceTarget>,
        page: PageShown,
    ) -> PathStep {
        match place {
            Some(place) if self.names_a_place() => PathStep::Open(place),
            _ => self.after_typing(&self.words, page),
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
        }
    }

    fn in_crowbar(words: &str) -> SearchPath {
        SearchPath::in_app(crowbar(), words)
    }

    #[test]
    fn typing_searches_where_the_field_is() {
        for (path, words, page, expected) in [
            (
                SearchPath::default(),
                "git",
                PageShown::Other,
                PathStep::Results(SearchPath::everything("git")),
            ),
            (
                in_crowbar(""),
                "git",
                PageShown::Results,
                PathStep::Results(in_crowbar("git")),
            ),
            (
                in_crowbar("git"),
                "",
                PageShown::Results,
                PathStep::Results(in_crowbar("")),
            ),
            (
                SearchPath::everything("git"),
                "",
                PageShown::Results,
                PathStep::Discover,
            ),
            (
                SearchPath::everything("git"),
                " ",
                PageShown::Other,
                PathStep::Stay,
            ),
        ] {
            assert_eq!(path.after_typing(words, page), expected, "{path:?}");
        }
    }

    #[test]
    fn backspace_at_the_start_takes_the_app_away() {
        for (path, expected) in [
            (in_crowbar(""), PathStep::Discover),
            (
                in_crowbar("git"),
                PathStep::Results(SearchPath::everything("git")),
            ),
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
            (SearchPath::everything("git"), PathStep::Discover),
            (SearchPath::default(), PathStep::Stay),
        ] {
            assert_eq!(path.after_clear(PageShown::Results), expected, "{path:?}");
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
            assert_eq!(path.after_enter(found.cloned(), PageShown::Other), expected);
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
    fn the_app_takes_the_place_of_the_placeholder_until_the_page_is_left() {
        assert_eq!(in_crowbar("").placeholder(), None);
        assert_eq!(SearchPath::default().placeholder(), Some(text::PLACEHOLDER));
        assert_eq!(
            in_crowbar("git").away_from_results(),
            SearchPath::everything("git")
        );
    }
}
