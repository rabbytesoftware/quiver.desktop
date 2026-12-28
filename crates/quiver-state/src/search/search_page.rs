use super::asked_for::AskedFor;
use super::{
    apps_for, build_results, AppPage, AppsForInput, ForGroup, ResultsInput, ResultsModel,
    SearchPath, Selection, SortKey,
};
use crate::domain::{AcceptedType, ArrowEntry};
use crate::library::rows::row_named;
use crate::namespace::bare_namespace;
use crate::store::SearchState;
use crate::theme::{NamedArt, PageArt};

#[derive(Clone, Copy)]
pub struct SearchPage<'a> {
    pub path: &'a SearchPath,
    pub state: &'a SearchState,
    pub library: &'a [ArrowEntry],
    pub show_self_components: bool,
    pub only_for: Option<&'a str>,
    pub selection: &'a Selection,
    pub sort: SortKey,
}

impl SearchPage<'_> {
    pub fn results(&self) -> ResultsModel {
        let ask = self.path.ask();
        let state = self.state;
        let is_answer = state.query == ask.words && state.extends == ask.extends;
        let answered = |entries| match is_answer {
            true => entries,
            false => &[][..],
        };
        let accepts = types_of(self.path, self.library);
        let app = self.path.app.as_ref().map(|app| AppPage {
            namespace: &app.namespace,
            accepts,
        });
        build_results(&ResultsInput {
            query: &self.path.words,
            app_page: app.as_ref(),
            library: self.library,
            phase: state.phase,
            local: answered(&state.local),
            streamed: answered(&state.streamed),
            summary: state.summary.as_ref().filter(|_| is_answer),
            local_error: state.local_error,
            pass_failed: state.pass_failed,
            show_self_components: self.show_self_components,
            only_for: self.only_for,
            selection: self.selection,
            sort: self.sort,
        })
    }

    pub fn apps(
        &self,
        results: &ResultsModel,
        filter: &str,
    ) -> ForGroup {
        apps_for(&AppsForInput {
            answer: &results.answer,
            library: self.library,
            left_out: &self.left_out(),
            words: &self.path.words,
            filter,
        })
    }

    fn left_out(&self) -> Vec<&str> {
        let asked = AskedFor {
            words: &self.path.words,
            library: self.library,
            only_for: self.only_for,
        };
        let known = self.state.local.iter().chain(&self.state.streamed);
        let left_out = known.filter(|found| !asked.lists(found));
        left_out
            .map(|found| bare_namespace(&found.namespace))
            .collect()
    }
}

pub fn types_of<'a>(
    path: &'a SearchPath,
    library: &'a [ArrowEntry],
) -> &'a [AcceptedType] {
    let Some(app) = &path.app else {
        return &[];
    };
    match row_named(library, &app.namespace) {
        Some(row) => &row.accepts,
        None => &app.accepts,
    }
}

pub fn art_of(
    path: &SearchPath,
    library: &[ArrowEntry],
) -> Option<NamedArt> {
    let app = path.app.as_ref()?;
    let kept = row_named(library, &app.namespace);
    Some(NamedArt::Shown(PageArt {
        namespace: app.namespace.clone(),
        banner: kept.and_then(|row| row.banner.clone()),
        icon: kept.map_or_else(|| app.icon.clone(), |row| row.icon.clone()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Extends, SearchEntry};
    use crate::library::fixtures::plain;
    use crate::namespace::name_in;
    use crate::search::relevance::fixtures::entry as found;
    use crate::search::{AppInField, DEFAULT_SORT};
    use crate::store::SearchPhase;

    const APP: &str = "github.com/x/app";

    fn types(key: &str) -> Vec<AcceptedType> {
        vec![AcceptedType {
            key: key.into(),
            ..AcceptedType::default()
        }]
    }

    fn page_of_the_app() -> SearchPath {
        let app = AppInField {
            namespace: APP.into(),
            name: "App".into(),
            icon: None,
            accepts: types("found"),
        };
        SearchPath::in_app(app, "")
    }

    #[test]
    fn the_types_come_from_the_library_and_else_from_the_way_there() {
        let kept = ArrowEntry {
            accepts: types("kept"),
            ..plain(&format!("{APP}@stable"))
        };
        let path = page_of_the_app();
        assert_eq!(types_of(&path, &[kept]), types("kept"));
        assert_eq!(types_of(&path, &[]), types("found"));
        assert!(types_of(&SearchPath::everything("rust"), &[]).is_empty());
    }

    #[test]
    fn an_answer_to_other_words_is_not_shown() {
        let found = found("github.com/a/rust", "rust");
        let state = SearchState {
            query: "rust".into(),
            phase: SearchPhase::Settled,
            streamed: vec![found],
            ..SearchState::default()
        };
        for (words, count) in [("rust", 1), ("rus", 0)] {
            let path = SearchPath::everything(words);
            let page = SearchPage {
                path: &path,
                state: &state,
                library: &[],
                show_self_components: true,
                only_for: None,
                selection: &Selection::default(),
                sort: DEFAULT_SORT,
            };
            assert_eq!(page.results().count, count, "{words}");
        }
    }

    #[test]
    fn the_page_of_an_app_wears_the_art_of_the_app() {
        let kept = ArrowEntry {
            banner: Some("kept.png".into()),
            ..plain(&format!("{APP}@stable"))
        };
        for (library, banner) in [(vec![kept], Some("kept.png")), (vec![], None)] {
            let Some(NamedArt::Shown(art)) = art_of(&page_of_the_app(), &library) else {
                panic!("the page of an app has an art");
            };
            assert_eq!(art.banner.as_deref(), banner);
        }
        assert_eq!(art_of(&SearchPath::everything("rust"), &[]), None);
    }

    fn on(
        made_for: &str,
        name: &str,
    ) -> SearchEntry {
        SearchEntry {
            compatible_os: vec![made_for.into()],
            ..found(&format!("github.com/a/{name}"), "rust")
        }
    }

    #[test]
    fn what_does_not_fit_is_left_out_of_both_lanes_and_of_the_apps_that_are_offered() {
        let extension = SearchEntry {
            extends: Some(Extends {
                namespace: "github.com/a/mac-app".into(),
                extension_type: "tool".into(),
            }),
            ..on("linux", "tool")
        };
        let app = SearchEntry {
            accepts: types("tool"),
            ..on("mac", "mac-app")
        };
        let state = |words: &str| SearchState {
            query: words.into(),
            phase: SearchPhase::Settled,
            local: vec![on("linux", "local"), on("mac", "local-mac"), app.clone()],
            streamed: vec![extension.clone(), on("mac", "kept"), on("mac", "mac")],
            ..SearchState::default()
        };
        let library = [plain("github.com/a/kept@stable")];
        let everything = ["kept", "local", "local-mac", "mac", "mac-app", "tool"];
        for (words, only_for, wanted, apps) in [
            ("rust", Some("linux"), &["kept", "local", "tool"][..], 0),
            ("rust", None, &everything, 1),
            (
                "github.com/a/mac",
                Some("linux"),
                &["kept", "mac", "tool"],
                0,
            ),
        ] {
            let (path, state) = (SearchPath::everything(words), state(words));
            let page = SearchPage {
                path: &path,
                state: &state,
                library: &library,
                show_self_components: true,
                only_for,
                selection: &Selection::default(),
                sort: DEFAULT_SORT,
            };
            let results = page.results();
            let answer = results.answer.iter();
            let mut names: Vec<&str> = answer.map(|it| name_in(&it.namespace)).collect();
            names.sort_unstable();
            assert_eq!(names, wanted, "{words} {only_for:?}");
            assert_eq!(page.apps(&results, "").total, apps, "{words} {only_for:?}");
        }
    }
}
