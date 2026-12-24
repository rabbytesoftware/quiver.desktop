use super::{
    apps_for, build_results, AppPage, AppsForInput, ForGroup, ResultsInput, ResultsModel,
    SearchPath, Selection, SortKey,
};
use crate::domain::{AcceptedType, ArrowEntry};
use crate::library::rows::row_named;
use crate::store::SearchState;
use crate::theme::{NamedArt, PageArt};

#[derive(Clone, Copy)]
pub struct SearchPage<'a> {
    pub path: &'a SearchPath,
    pub state: &'a SearchState,
    pub library: &'a [ArrowEntry],
    pub show_self_components: bool,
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
            words: &self.path.words,
            filter,
        })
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
    use crate::library::fixtures::plain;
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
        let found = crate::search::relevance::fixtures::entry("github.com/a/rust", "rust");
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
}
