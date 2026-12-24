use super::badge::BadgePolicy;
use super::model::{os_families, RevealFacts, TileInput, TileKind};
use super::Marks;
use crate::arrow_details::RunState;
use crate::domain::{ArrowEntry, CollectionListItem, SearchEntry};
use crate::i18n::en::arrow;
use crate::library::ListedArrow;

fn newest(entry: &SearchEntry) -> String {
    entry.versions.last().cloned().unwrap_or_default()
}

impl TileInput {
    pub fn from_arrow_entry(entry: &ArrowEntry) -> Self {
        Self {
            description: entry.description.clone(),
            icon: entry.icon.clone(),
            banner: entry.banner.clone(),
            version: entry.version.clone(),
            state: Some(entry.state.into()),
            user_installed: true,
            start_label: Some(arrow::ACTION_START),
            marks: Marks::from(entry),
            reveal: RevealFacts {
                text: entry.version.clone(),
                ..RevealFacts::default()
            },
            ..Self::arrow(&entry.namespace, &entry.name)
        }
    }

    pub fn from_listed(listed: &ListedArrow) -> Self {
        let Some(row) = &listed.row else {
            return Self::from_search_entry(&listed.found);
        };
        Self {
            policy: BadgePolicy::WithLibraryState,
            reveal: search_reveal(&listed.found),
            ..Self::from_arrow_entry(row)
        }
    }

    pub fn from_search_entry(entry: &SearchEntry) -> Self {
        let state = if entry.installed {
            RunState::Ready
        } else {
            RunState::Absent
        };
        Self {
            description: entry.description.clone(),
            icon: entry.icon.clone(),
            banner: entry.banner.clone(),
            version: newest(entry),
            state: Some(state),
            user_installed: entry.installed,
            policy: BadgePolicy::WithLibraryState,
            reveal: search_reveal(entry),
            marks: Marks::from(entry),
            ..Self::arrow(&entry.namespace, &entry.name)
        }
    }

    pub fn from_collection_item(
        item: &CollectionListItem,
        count_label: String,
    ) -> Self {
        Self {
            kind: TileKind::Collection,
            description: item.description.clone(),
            reveal: RevealFacts {
                text: count_label.clone(),
                ..RevealFacts::default()
            },
            custom_badge: Some(count_label),
            ..Self::arrow(&item.namespace, &item.name)
        }
    }
}

pub fn search_reveal(entry: &SearchEntry) -> RevealFacts {
    use crate::domain::SearchProvenance;
    use crate::i18n::en::search;
    let held = entry.installed || entry.provenance.is_some();
    let held_as = held.then_some(match entry.provenance {
        Some(SearchProvenance::Dependency) => search::PROVENANCE_DEPENDENCY,
        Some(SearchProvenance::Collection) => search::PROVENANCE_COLLECTION,
        Some(SearchProvenance::Seen) => search::PROVENANCE_SEEN,
        _ => search::PROVENANCE_INSTALLED,
    });
    RevealFacts {
        text: newest(entry),
        held_as,
        os: (!held).then(|| os_families(&entry.compatible_os)),
        stars: entry.stars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowState, SearchProvenance};
    use crate::library::fixtures::entry;
    use crate::tile::{build_tile, CardButton, TileBadgeKind};

    fn search(installed: bool) -> SearchEntry {
        SearchEntry {
            namespace: "github.com/a/b".into(),
            name: "B".into(),
            description: "d".into(),
            tags: vec![],
            icon: None,
            banner: None,
            versions: vec![],
            compatible_os: vec![],
            provenance: Some(SearchProvenance::Seen),
            installed,
            known: true,
            stars: None,
            source: None,
            origin: None,
            confidence: None,
            ..SearchEntry::default()
        }
    }

    #[test]
    fn search_results_say_whether_you_have_them() {
        let kind = |installed| {
            build_tile(&TileInput::from_search_entry(&search(installed)))
                .badge
                .unwrap()
                .kind
        };
        assert_eq!(kind(true), TileBadgeKind::Installed);
        assert_eq!(kind(false), TileBadgeKind::NotInstalled);
    }

    #[test]
    fn a_listed_arrow_takes_its_state_and_version_from_its_row() {
        let found = search(false);
        let row = ArrowEntry {
            state: ArrowState::Outdated,
            ..entry("github.com/a/b@stable", "B")
        };
        let kept = ListedArrow {
            found: found.clone(),
            row: Some(row.clone()),
        };
        assert_eq!(
            TileInput::from_listed(&kept),
            TileInput {
                policy: BadgePolicy::WithLibraryState,
                reveal: search_reveal(&found),
                ..TileInput::from_arrow_entry(&row)
            }
        );
        let new = ListedArrow {
            found: found.clone(),
            row: None,
        };
        assert_eq!(
            TileInput::from_listed(&new),
            TileInput::from_search_entry(&found)
        );
    }

    #[test]
    fn a_card_knows_the_version_it_acts_on() {
        let found = SearchEntry {
            versions: vec!["v1".into(), "v3".into()],
            ..search(true)
        };
        let row = ArrowEntry {
            version: "v2".into(),
            ..entry("github.com/a/b@stable", "B")
        };
        for (row, expected) in [(Some(row), "v2"), (None, "v3")] {
            let found = found.clone();
            let card = TileInput::from_listed(&ListedArrow { found, row });
            assert_eq!(card.version, expected);
        }
    }

    #[test]
    fn a_card_of_something_behind_offers_the_update_only_on_its_apps_page() {
        let listed = ListedArrow {
            found: search(true),
            row: Some(ArrowEntry {
                state: ArrowState::Outdated,
                ..entry("github.com/a/b@stable", "B")
            }),
        };
        for (page_of, button) in [
            (None, None),
            (
                Some("github.com/a/app@stable".to_owned()),
                Some(CardButton::Update),
            ),
        ] {
            let tile = build_tile(&TileInput {
                page_of,
                ..TileInput::from_listed(&listed)
            });
            assert_eq!(
                (tile.namespace.as_str(), tile.button),
                ("github.com/a/b@stable", button)
            );
        }
    }

    #[test]
    fn a_library_arrow_starts_from_its_live_state() {
        let entry = ArrowEntry {
            namespace: "github.com/a/b@stable".into(),
            name: "B".into(),
            description: "d".into(),
            tags: vec![],
            icon: None,
            banner: None,
            version: "v1".into(),
            state: ArrowState::Running,
            active_run: None,
            last_return: None,
            last_used_at: None,
            origin: None,
            confidence: None,
            ..ArrowEntry::default()
        };
        let tile = build_tile(&TileInput::from_arrow_entry(&entry));
        assert_eq!(tile.badge.unwrap().kind, TileBadgeKind::Running);
        let ready = ArrowEntry {
            state: ArrowState::Ready,
            ..entry
        };
        assert!(build_tile(&TileInput::from_arrow_entry(&ready))
            .hover_action
            .is_some());
    }

    #[test]
    fn a_collection_tile_wears_its_arrow_count() {
        let item = CollectionListItem {
            namespace: "github.com/a/c".into(),
            name: "C".into(),
            description: "d".into(),
            tags: vec![],
            followed: true,
            arrow_count: 3,
        };
        let tile = build_tile(&TileInput::from_collection_item(&item, "3 arrows".into()));
        assert_eq!(
            tile.badge.unwrap().kind,
            TileBadgeKind::Custom("3 arrows".into())
        );
        assert!(tile.hover_action.is_none());
    }
}
