mod home_eyebrow;
mod home_input;
mod home_section;

use std::cmp::Reverse;

use super::shelves::{is_snapshot_empty, popular_shelf, PopularShelf};
use crate::domain::{is_quiver_own_component, ArrowEntry, CollectionListItem};
use crate::i18n::{
    en::{design, home as text},
    Translator,
};
use crate::library::LibraryArrow;

pub use home_eyebrow::HomeEyebrow;
pub use home_input::HomeInput;
pub use home_section::HomeSection;

const CONTINUE_LIMIT: usize = 3;
const LIBRARY_PREVIEW: usize = 8;

#[derive(Clone, PartialEq, Debug)]
pub struct HomeModel {
    pub eyebrow: HomeEyebrow,
    pub empty: bool,
    pub sections: Vec<HomeSection>,
    pub recents: Vec<ArrowEntry>,
    pub popular: PopularShelf,
    pub library_preview: Vec<ArrowEntry>,
    pub library_total: usize,
    pub collections: Vec<CollectionListItem>,
}

impl HomeModel {
    pub fn count_text(
        &self,
        section: HomeSection,
        translator: &Translator,
    ) -> Option<String> {
        let (key, count) = match section {
            HomeSection::Popular => (design::POPULAR_LOADED, self.popular.loaded),
            HomeSection::Library => (text::ARROWS_COUNT, self.library_total),
            HomeSection::Collections => (text::FOLLOWED_COUNT, self.collections.len()),
            HomeSection::Continue | HomeSection::Skeleton => return None,
        };
        Some(translator.t_count(key, count))
    }

    pub fn link_text(
        &self,
        section: HomeSection,
        translator: &Translator,
    ) -> Option<String> {
        match section {
            HomeSection::Continue | HomeSection::Skeleton => None,
            HomeSection::Library if self.library_total > 1 => {
                Some(translator.t_count(text::VIEW_ALL_ARROWS, self.library_total))
            }
            HomeSection::Popular | HomeSection::Library | HomeSection::Collections => {
                Some(translator.t(text::VIEW_ALL))
            }
        }
    }
}

pub fn build_home(input: &HomeInput<'_>) -> HomeModel {
    let library: Vec<&LibraryArrow> = input
        .arrows
        .iter()
        .filter(|arrow| {
            input.show_self_components || !is_quiver_own_component(&arrow.entry.namespace)
        })
        .collect();
    let recents = last_used(&library);
    let popular = popular_shelf(input.home, input.arrows, input.category);
    let sections: Vec<HomeSection> = [
        (HomeSection::Continue, !recents.is_empty()),
        (HomeSection::Popular, popular.hero.is_some()),
        (HomeSection::Skeleton, is_filling(input)),
        (HomeSection::Library, !library.is_empty()),
        (HomeSection::Collections, !input.collections.is_empty()),
    ]
    .into_iter()
    .filter_map(|(section, has_something)| has_something.then_some(section))
    .collect();
    HomeModel {
        eyebrow: eyebrow(input, &library),
        empty: sections.is_empty() && !input.is_loading(),
        sections,
        recents,
        popular,
        library_preview: first_by_name(&library),
        library_total: library.len(),
        collections: by_name(input.collections),
    }
}

fn eyebrow(
    input: &HomeInput<'_>,
    library: &[&LibraryArrow],
) -> HomeEyebrow {
    let installed = library
        .iter()
        .filter(|arrow| arrow.run_state().is_installed());
    HomeEyebrow {
        host: input.remote.is_on().then(|| input.host_name.to_owned()),
        installed: installed.count(),
    }
}

fn last_used(library: &[&LibraryArrow]) -> Vec<ArrowEntry> {
    let mut used: Vec<&ArrowEntry> = library
        .iter()
        .map(|arrow| &arrow.entry)
        .filter(|entry| entry.last_used_at.is_some())
        .collect();
    used.sort_by_key(|entry| Reverse(entry.last_used_at.as_deref()));
    used.into_iter().take(CONTINUE_LIMIT).cloned().collect()
}

fn first_by_name(library: &[&LibraryArrow]) -> Vec<ArrowEntry> {
    let mut apps: Vec<&ArrowEntry> = library
        .iter()
        .filter(|arrow| !arrow.is_extension())
        .map(|arrow| &arrow.entry)
        .collect();
    apps.sort_by_key(|entry| (entry.name.to_lowercase(), entry.name.clone()));
    apps.into_iter().take(LIBRARY_PREVIEW).cloned().collect()
}

fn by_name(collections: &[CollectionListItem]) -> Vec<CollectionListItem> {
    let mut sorted = collections.to_vec();
    sorted.sort_by_key(|collection| (collection.name.to_lowercase(), collection.name.clone()));
    sorted
}

fn is_filling(input: &HomeInput<'_>) -> bool {
    is_snapshot_empty(input.home) && input.home.is_some_and(|home| home.refreshing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowState, Home, HomeShelf, SearchEntry};
    use crate::library::fixtures::{entry, extension, used};
    use crate::search::relevance::fixtures::entry as found;
    use crate::settings::RemoteControl;

    fn input<'a>(
        arrows: &'a [LibraryArrow],
        collections: &'a [CollectionListItem],
        home: Option<&'a Home>,
    ) -> HomeInput<'a> {
        HomeInput {
            arrows,
            collections,
            home,
            category: None,
            remote: RemoteControl::Off,
            host_name: "Workshop",
            catalog_loading: false,
            collections_loading: false,
            home_loading: false,
            show_self_components: true,
        }
    }

    fn collection(name: &str) -> CollectionListItem {
        CollectionListItem {
            namespace: format!("github.com/x/{name}"),
            name: name.into(),
            description: String::new(),
            tags: vec![],
            followed: true,
            arrow_count: 1,
        }
    }

    fn home_of(
        names: &[&str],
        refreshing: bool,
    ) -> Home {
        let arrows = names
            .iter()
            .map(|name| SearchEntry {
                provenance: None,
                ..found(name, name)
            })
            .collect();
        Home {
            shelves: vec![HomeShelf {
                id: "popular".into(),
                title: "Popular".into(),
                refreshed_at: None,
                arrows,
            }],
            refreshing,
        }
    }

    fn names(entries: &[ArrowEntry]) -> Vec<&str> {
        entries.iter().map(|entry| entry.name.as_str()).collect()
    }

    #[test]
    fn the_eyebrow_counts_what_is_installed_and_names_a_host_only_with_remote_control() {
        let mut waiting: LibraryArrow = entry("b", "b").into();
        waiting.entry.state = ArrowState::Absent;
        let arrows = [
            entry("a", "a").into(),
            waiting,
            extension("theme", "a", Some("a")),
        ];
        for (remote, host) in [
            (RemoteControl::Off, None),
            (RemoteControl::On, Some("Workshop".to_owned())),
        ] {
            let model = build_home(&HomeInput {
                remote,
                ..input(&arrows, &[], None)
            });
            assert_eq!(model.eyebrow, HomeEyebrow { host, installed: 2 });
        }
    }

    #[test]
    fn continue_is_the_three_last_used() {
        let arrows = [
            used("a", "2026-01-01"),
            entry("b", "b").into(),
            used("c", "2026-03-01"),
            used("d", "2026-02-01"),
            used("e", "2026-04-01"),
        ];
        let model = build_home(&input(&arrows, &[], None));
        assert_eq!(names(&model.recents), ["e", "c", "d"]);
    }

    #[test]
    fn the_library_shows_eight_apps_by_name_and_counts_extensions_too() {
        let mut arrows: Vec<LibraryArrow> = (0..9)
            .map(|n| entry(&format!("n{n}"), &format!("Arrow {}", 8 - n)).into())
            .collect();
        arrows.push(extension("a-theme", "n1", Some("n1")));
        let model = build_home(&input(&arrows, &[], None));
        assert_eq!(
            names(&model.library_preview),
            [
                "Arrow 0", "Arrow 1", "Arrow 2", "Arrow 3", "Arrow 4", "Arrow 5", "Arrow 6",
                "Arrow 7"
            ]
        );
        assert_eq!(model.library_total, 10);
    }

    #[test]
    fn quivers_own_arrows_hide_when_the_person_hid_them() {
        let arrows = [
            entry("github.com/rabbytesoftware/quiver.core", "Core").into(),
            entry("x", "X").into(),
        ];
        for (show_self_components, expected) in [(true, vec!["Core", "X"]), (false, vec!["X"])] {
            let model = build_home(&HomeInput {
                show_self_components,
                ..input(&arrows, &[], None)
            });
            assert_eq!(names(&model.library_preview), expected);
        }
    }

    #[test]
    fn every_followed_collection_shows_by_name() {
        let followed = ["e", "D", "c", "b", "a"].map(collection);
        let model = build_home(&input(&[], &followed, None));
        assert_eq!(model.collections, ["a", "b", "c", "D", "e"].map(collection));
    }

    #[test]
    fn the_shelves_stand_in_one_order_and_only_with_something_in_them() {
        let arrows = [used("x", "2026-01-01")];
        let followed = [collection("c")];
        let filled = home_of(&["p"], false);
        let filling = home_of(&[], true);
        for (arrows, followed, home, expected) in [
            (
                &arrows[..],
                &followed[..],
                Some(&filled),
                vec![
                    HomeSection::Continue,
                    HomeSection::Popular,
                    HomeSection::Library,
                    HomeSection::Collections,
                ],
            ),
            (
                &[][..],
                &[][..],
                Some(&filling),
                vec![HomeSection::Skeleton],
            ),
            (&[][..], &[][..], None, vec![]),
        ] {
            let model = build_home(&input(arrows, followed, home));
            assert_eq!(model.empty, expected.is_empty());
            assert_eq!(model.sections, expected);
        }
    }

    #[test]
    fn it_is_not_empty_while_something_still_loads() {
        for (catalog_loading, collections_loading, home_loading) in [
            (true, false, false),
            (false, true, false),
            (false, false, true),
        ] {
            let model = build_home(&HomeInput {
                catalog_loading,
                collections_loading,
                home_loading,
                ..input(&[], &[], None)
            });
            assert!(!model.empty);
        }
    }

    #[test]
    fn a_heading_says_how_many_and_where_the_rest_is() {
        let translator = Translator::new(crate::i18n::Locale::En);
        let one = [entry("x", "X").into()];
        let two = [entry("x", "X").into(), entry("y", "Y").into()];
        let followed = [collection("c")];
        let home = home_of(&["p", "q"], false);
        for (arrows, section, count, link) in [
            (&two[..], HomeSection::Continue, None, None),
            (
                &two[..],
                HomeSection::Popular,
                Some("2 loaded"),
                Some("View all"),
            ),
            (
                &two[..],
                HomeSection::Library,
                Some("2 arrows"),
                Some("View all 2 arrows"),
            ),
            (
                &one[..],
                HomeSection::Library,
                Some("1 arrow"),
                Some("View all"),
            ),
            (
                &one[..],
                HomeSection::Collections,
                Some("1 followed"),
                Some("View all"),
            ),
        ] {
            let model = build_home(&input(arrows, &followed, Some(&home)));
            assert_eq!(
                (
                    model.count_text(section, &translator),
                    model.link_text(section, &translator)
                ),
                (count.map(str::to_owned), link.map(str::to_owned)),
                "{section:?}"
            );
        }
    }
}
