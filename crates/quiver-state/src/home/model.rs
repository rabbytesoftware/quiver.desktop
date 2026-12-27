mod cards;
mod home_input;
mod home_section;

use std::cmp::Reverse;

use super::shelves::{popular_shelf, PopularShelf};
use crate::collections::sorted_collections;
use crate::domain::{is_quiver_own_component, ArrowEntry, CollectionListItem};
use crate::i18n::{en::home as text, Translator};
use crate::theme::{NamedArt, PageArt};
use crate::tile::TileInput;

pub use home_input::HomeInput;
pub use home_section::HomeSection;

const CONTINUE_LIMIT: usize = 3;
const LIBRARY_PREVIEW: usize = 8;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct HomeModel {
    pub empty: bool,
    pub is_unreachable: bool,
    pub sections: Vec<HomeSection>,
    pub recents: Vec<ArrowEntry>,
    pub popular: PopularShelf,
    pub library_preview: Vec<ArrowEntry>,
    pub library_total: usize,
    pub collections: Vec<CollectionListItem>,
}

impl HomeModel {
    pub fn is_awaiting_popular(&self) -> bool {
        self.sections.contains(&HomeSection::Skeleton)
    }

    pub fn art(&self) -> Option<NamedArt> {
        let shown = TileInput::from_listed(self.popular.hero.as_ref()?);
        Some(NamedArt::Shown(PageArt {
            namespace: shown.namespace,
            banner: shown.banner,
            icon: shown.icon,
        }))
    }

    pub fn link_text(
        &self,
        section: HomeSection,
        translator: &Translator,
    ) -> Option<String> {
        match section {
            HomeSection::Continue => None,
            HomeSection::Library if self.library_total > 1 => {
                Some(translator.t_count(text::VIEW_ALL_ARROWS, self.library_total))
            }
            HomeSection::Popular
            | HomeSection::Skeleton
            | HomeSection::Library
            | HomeSection::Collections => Some(translator.t(text::VIEW_ALL)),
        }
    }
}

pub fn build_home(input: &HomeInput<'_>) -> HomeModel {
    let library: Vec<&ArrowEntry> = input
        .arrows
        .iter()
        .filter(|arrow| input.show_self_components || !is_quiver_own_component(&arrow.namespace))
        .collect();
    let recents = last_used(&library);
    let popular = popular_shelf(input.home, input.arrows, input.category);
    let sections: Vec<HomeSection> = [
        (HomeSection::Continue, !recents.is_empty()),
        (HomeSection::Popular, popular.hero.is_some()),
        (HomeSection::Skeleton, input.is_awaiting_home()),
        (HomeSection::Library, !library.is_empty()),
        (HomeSection::Collections, !input.collections.is_empty()),
    ]
    .into_iter()
    .filter_map(|(section, has_something)| has_something.then_some(section))
    .collect();
    HomeModel {
        is_unreachable: input.is_unreachable(),
        empty: sections.is_empty() && !input.is_loading(),
        sections,
        recents,
        popular,
        library_preview: first_by_name(&library),
        library_total: library.len(),
        collections: sorted_collections(input.collections),
    }
}

fn last_used(library: &[&ArrowEntry]) -> Vec<ArrowEntry> {
    let mut used: Vec<&ArrowEntry> = library
        .iter()
        .copied()
        .filter(|entry| entry.last_used_at.is_some())
        .collect();
    used.sort_by_key(|entry| Reverse(entry.last_used_at.as_deref()));
    used.into_iter().take(CONTINUE_LIMIT).cloned().collect()
}

fn first_by_name(library: &[&ArrowEntry]) -> Vec<ArrowEntry> {
    let mut apps: Vec<&ArrowEntry> = library
        .iter()
        .copied()
        .filter(|arrow| arrow.extends.is_none())
        .collect();
    apps.sort_by_key(|entry| (entry.name.to_lowercase(), entry.name.clone()));
    apps.into_iter().take(LIBRARY_PREVIEW).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CollectionMedia, Home, HomeShelf, SearchEntry};
    use crate::library::fixtures::{entry, extension, used};
    use crate::library::ListedArrow;
    use crate::search::relevance::fixtures::entry as found;
    use crate::store::CatalogStatus;

    fn input<'a>(
        arrows: &'a [ArrowEntry],
        collections: &'a [CollectionListItem],
        home: Option<&'a Home>,
    ) -> HomeInput<'a> {
        HomeInput {
            arrows,
            collections,
            home,
            category: None,
            catalog: CatalogStatus::Ready,
            is_connected: true,
            collections_loading: false,
            home_failed: false,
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
            media: CollectionMedia::default(),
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
                refreshed_at: Some("2026-12-25T00:00:00Z".into()),
                arrows,
            }],
            refreshing,
        }
    }

    fn names(entries: &[ArrowEntry]) -> Vec<&str> {
        entries.iter().map(|entry| entry.name.as_str()).collect()
    }

    #[test]
    fn a_host_that_answers_nothing_is_unreachable_until_something_is_known() {
        let kept = [entry("a", "a")];
        for (arrows, is_connected, catalog, home_failed, expected) in [
            (&[][..], true, CatalogStatus::Ready, true, true),
            (&[][..], false, CatalogStatus::Error, false, true),
            (&[][..], true, CatalogStatus::Error, false, false),
            (&kept[..], false, CatalogStatus::Error, true, false),
        ] {
            let model = build_home(&HomeInput {
                catalog,
                is_connected,
                home_failed,
                ..input(arrows, &[], None)
            });
            assert_eq!(model.is_unreachable, expected, "{catalog:?}");
        }
    }

    #[test]
    fn the_page_wears_the_picture_of_its_large_card() {
        let home = home_of(&["h/o/one", "h/o/two"], false);
        let kept = ArrowEntry {
            banner: Some("kept.png".into()),
            ..entry("h/o/one@stable", "one")
        };
        for (arrows, namespace, banner) in [
            (&[kept][..], "h/o/one@stable", Some("kept.png")),
            (&[][..], "h/o/one", None),
        ] {
            let art = PageArt {
                namespace: namespace.into(),
                banner: banner.map(Into::into),
                icon: None,
            };
            let model = build_home(&input(arrows, &[], Some(&home)));
            assert_eq!(model.art(), Some(NamedArt::Shown(art)));
        }
        assert_eq!(build_home(&input(&[], &[], None)).art(), None);
    }

    #[test]
    fn continue_is_the_three_last_used() {
        let arrows = [
            used("a", "2026-01-01"),
            entry("b", "b"),
            used("c", "2026-03-01"),
            used("d", "2026-02-01"),
            used("e", "2026-04-01"),
        ];
        let model = build_home(&input(&arrows, &[], None));
        assert_eq!(names(&model.recents), ["e", "c", "d"]);
    }

    #[test]
    fn the_library_shows_eight_apps_by_name_and_counts_extensions_too() {
        let mut arrows: Vec<ArrowEntry> = (0..9)
            .map(|n| entry(&format!("n{n}"), &format!("Arrow {}", 8 - n)))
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
            entry("github.com/rabbytesoftware/quiver.core", "Core"),
            entry("x", "X"),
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
        let bare = home_of(&[], false);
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
            (&[][..], &[][..], None, vec![HomeSection::Skeleton]),
            (&[][..], &[][..], Some(&bare), vec![]),
        ] {
            let model = build_home(&input(arrows, followed, home));
            assert_eq!(model.empty, expected.is_empty());
            assert_eq!(model.sections, expected);
        }
    }

    #[test]
    fn popular_is_awaited_until_the_first_answer_or_a_failure() {
        let kept = [entry("a", "a")];
        for (is_connected, catalog, home_failed, is_awaited) in [
            (true, CatalogStatus::Ready, false, true),
            (false, CatalogStatus::Loading, false, true),
            (true, CatalogStatus::Ready, true, false),
            (false, CatalogStatus::Error, false, false),
        ] {
            let model = build_home(&HomeInput {
                catalog,
                is_connected,
                home_failed,
                ..input(&kept, &[], None)
            });
            assert_eq!(
                model.is_awaiting_popular(),
                is_awaited,
                "{is_connected} {catalog:?}"
            );
        }
    }

    #[test]
    fn placeholders_show_only_while_quiver_core_fills_an_empty_snapshot() {
        let (awaited, popular) = (vec![HomeSection::Skeleton], vec![HomeSection::Popular]);
        for (refreshing, was_filled, arrows, sections) in [
            (true, true, &[][..], awaited.clone()),
            (true, false, &[], awaited),
            (false, true, &[], vec![]),
            (false, false, &[], vec![]),
            (true, true, &["p"], popular.clone()),
            (true, false, &["p"], popular.clone()),
            (false, true, &["p"], popular.clone()),
            (false, false, &["p"], popular),
        ] {
            let mut home = home_of(arrows, refreshing);
            if !was_filled {
                home.shelves[0].refreshed_at = None;
            }
            let shown = home.shelves[0].arrows.iter();
            let shown: Vec<_> = shown
                .map(|found| ListedArrow::of(found.clone(), &[]))
                .collect();
            let expected = HomeModel {
                is_unreachable: false,
                empty: sections.is_empty(),
                sections,
                recents: vec![],
                popular: PopularShelf {
                    hero: shown.first().cloned(),
                    preview: shown,
                    categories: vec![],
                },
                library_preview: vec![],
                library_total: 0,
                collections: vec![],
            };
            let model = build_home(&input(&[], &[], Some(&home)));
            assert_eq!(model, expected, "{refreshing} {was_filled} {arrows:?}");
        }
    }

    #[test]
    fn it_is_not_empty_while_something_still_loads() {
        let bare = home_of(&[], false);
        for (is_catalog_loading, collections_loading) in [(true, false), (false, true)] {
            let model = build_home(&HomeInput {
                catalog: match is_catalog_loading {
                    true => CatalogStatus::Loading,
                    false => CatalogStatus::Ready,
                },
                collections_loading,
                ..input(&[], &[], Some(&bare))
            });
            assert!(!model.empty);
        }
    }

    #[test]
    fn a_heading_leads_to_the_whole_list_and_counts_only_the_library() {
        let translator = Translator::default();
        let one = [entry("x", "X")];
        let two = [entry("x", "X"), entry("y", "Y")];
        for (arrows, section, link) in [
            (&two[..], HomeSection::Continue, None),
            (&two[..], HomeSection::Popular, Some("View all")),
            (&two[..], HomeSection::Skeleton, Some("View all")),
            (&two[..], HomeSection::Library, Some("View all 2 arrows")),
            (&one[..], HomeSection::Library, Some("View all")),
            (&one[..], HomeSection::Collections, Some("View all")),
        ] {
            let model = build_home(&input(arrows, &[], None));
            assert_eq!(
                model.link_text(section, &translator),
                link.map(str::to_owned),
                "{section:?}"
            );
        }
    }
}
