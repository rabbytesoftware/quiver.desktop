use super::badge::BadgePolicy;
use super::model::{TileInput, TileKind};
use super::working::{runs_a_method_at_rest, steps_done};
use super::{Interface, Marks};
use crate::domain::{ArrowEntry, ArrowState, CollectionListItem, SearchEntry};
use crate::library::ListedArrow;
use crate::namespace::{bare_namespace, name_in};

fn newest(entry: &SearchEntry) -> String {
    entry.versions.last().cloned().unwrap_or_default()
}

impl TileInput {
    pub fn from_arrow_entry(entry: &ArrowEntry) -> Self {
        Self {
            opens: entry.namespace.clone(),
            description: entry.description.clone(),
            icon: entry.icon.clone(),
            banner: entry.banner.clone(),
            version: entry.version.clone(),
            state: (!entry.awaits_state).then_some(entry.state),
            user_installed: true,
            can_start: entry.can_start(),
            starts_on_the_host: entry.startable == Some(true),
            interface: Interface::from(entry),
            marks: Marks::from(entry),
            steps_done: steps_done(entry),
            runs_a_method: runs_a_method_at_rest(entry),
            ..Self::arrow(&entry.namespace, &entry.name)
        }
    }

    pub fn from_listed(listed: &ListedArrow) -> Self {
        let Some(row) = &listed.row else {
            return Self::from_search_entry(&listed.found);
        };
        Self {
            opens: bare_namespace(&row.namespace).to_owned(),
            policy: BadgePolicy::WithLibraryState,
            ..Self::from_arrow_entry(row)
        }
    }

    pub fn from_search_entry(entry: &SearchEntry) -> Self {
        let state = if entry.installed {
            ArrowState::Ready
        } else {
            ArrowState::Absent
        };
        Self {
            description: entry.description.clone(),
            icon: entry.icon.clone(),
            banner: entry.banner.clone(),
            version: newest(entry),
            state: Some(state),
            user_installed: entry.installed,
            policy: BadgePolicy::WithLibraryState,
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
            opens: item.namespace.clone(),
            description: item.description.clone(),
            icon: item.media.icon.clone(),
            banner: item.media.banner.clone(),
            version: name_in(&item.namespace).to_owned(),
            custom_badge: Some(count_label),
            ..Self::arrow(&item.namespace, &item.name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CollectionMedia, SearchProvenance};
    use crate::downloads::HostDownloads;
    use crate::library::fixtures::entry;
    use crate::tile::{build_tile, CardButton, TileBadgeKind};

    fn button_of(card: TileInput) -> Option<CardButton> {
        build_tile(&card.with_downloads(&HostDownloads::default(), str::to_owned)).button
    }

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
                opens: "github.com/a/b".into(),
                policy: BadgePolicy::WithLibraryState,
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
    fn a_card_of_something_behind_starts_in_a_list_and_updates_on_its_apps_page() {
        let listed = ListedArrow {
            found: search(true),
            row: Some(ArrowEntry {
                state: ArrowState::Outdated,
                ..entry("github.com/a/b@stable", "B")
            }),
        };
        for (page_of, button) in [
            (None, Some(CardButton::Start)),
            (
                Some("github.com/a/app@stable".to_owned()),
                Some(CardButton::Update),
            ),
        ] {
            let card = TileInput {
                page_of,
                ..TileInput::from_listed(&listed)
            };
            assert_eq!(card.namespace, "github.com/a/b@stable");
            assert_eq!(button_of(card), button);
        }
    }

    #[test]
    fn an_arrow_without_execute_has_no_start() {
        for (startable, button) in [
            (None, Some(CardButton::Start)),
            (Some(true), Some(CardButton::Start)),
            (Some(false), None),
        ] {
            let row = ArrowEntry {
                state: ArrowState::Ready,
                startable,
                ..entry("github.com/a/b@stable", "B")
            };
            let card = TileInput::from_arrow_entry(&row);
            assert_eq!(button_of(card), button, "{startable:?}");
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
        let card = TileInput::from_arrow_entry(&ready);
        assert_eq!(button_of(card), Some(CardButton::Start));
    }

    #[test]
    fn a_library_card_opens_its_own_row_and_a_found_card_the_arrow() {
        let row = entry("github.com/a/b@stable", "B");
        let found = SearchEntry {
            namespace: "github.com/a/b@v2".into(),
            ..SearchEntry::default()
        };
        let listed = |row| ListedArrow {
            found: found.clone(),
            row,
        };
        for (card, opens) in [
            (TileInput::from_arrow_entry(&row), "github.com/a/b@stable"),
            (TileInput::from_search_entry(&found), "github.com/a/b"),
            (TileInput::from_listed(&listed(None)), "github.com/a/b"),
            (
                TileInput::from_listed(&listed(Some(row.clone()))),
                "github.com/a/b",
            ),
        ] {
            assert_eq!(card.opens, opens);
        }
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
            media: CollectionMedia::default(),
        };
        let tile = build_tile(&TileInput::from_collection_item(&item, "3 arrows".into()));
        assert_eq!(
            tile.badge.unwrap().kind,
            TileBadgeKind::Custom("3 arrows".into())
        );
        assert_eq!((tile.button, tile.version.as_str()), (None, "c"));
    }
}
