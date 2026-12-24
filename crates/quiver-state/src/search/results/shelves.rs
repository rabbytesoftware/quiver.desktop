use super::super::app_page::list_on_app_page;
use super::ResultsInput;
use crate::domain::{is_held, SearchEntry};
use crate::library::{LibraryArrow, ListedArrow};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shelves {
    pub(super) vault: Vec<ListedArrow>,
    pub(super) network: Vec<ListedArrow>,
}

impl Shelves {
    pub(super) fn of(
        input: &ResultsInput<'_>,
        shown: Vec<SearchEntry>,
        extensions: &[&LibraryArrow],
    ) -> Self {
        let shown = shown.into_iter();
        let (vault, network) = match input.app_page {
            Some(_) => shown
                .map(|found| list_on_app_page(found, extensions))
                .partition(|listed| listed.found.installed),
            None => shown
                .map(|found| ListedArrow::of(found, input.library.iter()))
                .partition(|listed| listed.row.is_some() || is_held(&listed.found)),
        };
        Self { vault, network }
    }
}

#[cfg(test)]
mod tests {
    use super::super::results_input::fixtures::{held, network, settled};
    use super::*;
    use crate::domain::ArrowState;
    use crate::library::fixtures::{extension, plain};
    use crate::search::AppPage;

    const APP: &str = "github.com/x/app";
    const STABLE: &str = "github.com/x/app@stable";
    const BETA: &str = "github.com/x/app@beta";

    fn without_row(found: SearchEntry) -> ListedArrow {
        ListedArrow { found, row: None }
    }

    fn with_row(
        found: SearchEntry,
        arrow: &LibraryArrow,
    ) -> ListedArrow {
        ListedArrow {
            found,
            row: Some(arrow.entry.clone()),
        }
    }

    #[test]
    fn what_the_person_has_goes_to_the_vault_with_its_row() {
        let library = [plain("github.com/b/kept@stable")];
        let followed = held("github.com/a/followed", "followed");
        let kept = network("github.com/b/kept", "kept");
        let new = network("github.com/c/new", "new");
        let input = ResultsInput {
            library: &library,
            ..settled("")
        };
        assert_eq!(
            Shelves::of(
                &input,
                vec![followed.clone(), kept.clone(), new.clone()],
                &[]
            ),
            Shelves {
                vault: vec![without_row(followed), with_row(kept, &library[0])],
                network: vec![without_row(new)],
            }
        );
    }

    #[test]
    fn each_version_of_an_app_shows_what_is_installed_in_it() {
        let mut mine = extension("github.com/a/mine@stable", APP, Some(STABLE));
        mine.entry.state = ArrowState::Outdated;
        let mut later = extension("github.com/a/later@stable", APP, Some(STABLE));
        later.entry.state = ArrowState::Installing;
        let library = [plain(STABLE), plain(BETA), mine.clone(), later.clone()];
        let found = ["mine", "later"].map(|name| held(&format!("github.com/a/{name}"), name));
        let [found_mine, found_later] = found.clone();
        let not_installed = |found: &SearchEntry| SearchEntry {
            installed: false,
            ..found.clone()
        };
        for (namespace, vault, network) in [
            (
                STABLE,
                vec![with_row(found_mine.clone(), &mine)],
                vec![with_row(not_installed(&found_later), &later)],
            ),
            (
                BETA,
                vec![],
                vec![
                    without_row(not_installed(&found_mine)),
                    without_row(not_installed(&found_later)),
                ],
            ),
        ] {
            let page = AppPage {
                namespace,
                accepts: &[],
            };
            let input = ResultsInput {
                app_page: Some(&page),
                library: &library,
                ..settled("")
            };
            assert_eq!(
                Shelves::of(&input, found.to_vec(), &input.extensions()),
                Shelves { vault, network },
                "{namespace}"
            );
        }
    }
}
