use super::{ExtensionTab, ShelfInput};
use crate::arrow_details::settings_dialog::SettingsSection;
use crate::extensions::{ExtensionGroup, ExtensionsSection};
use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};
use crate::search::EmptyState;
use crate::tile::TileInput;

const MOST_SHOWN: usize = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExtensionShelf {
    pub is_shown: bool,
    pub title: String,
    pub placeholder: String,
    pub tabs: Vec<ExtensionTab>,
    pub chosen: usize,
    pub cards: Vec<TileInput>,
    pub line: Option<String>,
    pub link: Option<String>,
}

fn has_words(input: &ShelfInput<'_>) -> bool {
    !input.words.trim().is_empty()
}

fn kept<'a>(input: &ShelfInput<'a>) -> &'a [ExtensionGroup] {
    match input.section {
        ExtensionsSection::Installed(groups) => groups,
        ExtensionsSection::Nothing | ExtensionsSection::Search => &[],
    }
}

fn kept_cards(input: &ShelfInput<'_>) -> Vec<TileInput> {
    let groups = kept(input).iter();
    let mut entries: Vec<_> = groups
        .filter(|group| input.kind.is_none_or(|kind| kind == group.kind.key))
        .flat_map(|group| &group.rows)
        .collect();
    entries.sort_by_key(|entry| !entry.state.is_installed());
    entries
        .into_iter()
        .map(TileInput::from_arrow_entry)
        .collect()
}

fn found_cards(input: &ShelfInput<'_>) -> Vec<TileInput> {
    let found = input.found.vault.iter().chain(&input.found.network);
    found.map(TileInput::from_listed).collect()
}

fn count_of(
    input: &ShelfInput<'_>,
    kind: &str,
) -> usize {
    if has_words(input) {
        let mut types = input.found.facets.types.iter();
        return types
            .find(|found| found.value == kind)
            .map_or(0, |found| found.count);
    }
    let mut groups = kept(input).iter();
    groups
        .find(|group| group.kind.key == kind)
        .map_or(0, |group| group.rows.len())
}

fn count_of_all(input: &ShelfInput<'_>) -> usize {
    let kinds = input.accepts.iter();
    kinds.map(|kind| count_of(input, &kind.key)).sum()
}

fn tabs(
    input: &ShelfInput<'_>,
    tr: &Translator,
) -> Vec<ExtensionTab> {
    if input.accepts.len() < 2 {
        return Vec::new();
    }
    let kinds: Vec<ExtensionTab> = input
        .accepts
        .iter()
        .map(|kind| ExtensionTab {
            kind: Some(kind.key.clone()),
            label: kind.plural.clone(),
            count: count_of(input, &kind.key),
        })
        .collect();
    let all = ExtensionTab {
        kind: None,
        label: tr.t(page::EVERY_KIND),
        count: kinds.iter().map(|kind| kind.count).sum(),
    };
    std::iter::once(all).chain(kinds).collect()
}

fn said_of_nothing(
    input: &ShelfInput<'_>,
    tr: &Translator,
) -> Option<String> {
    if !has_words(input) {
        let is_installed = matches!(input.section, ExtensionsSection::Installed(_));
        return is_installed.then(|| tr.t(page::NO_EXTENSION));
    }
    match &input.found.empty {
        Some(empty @ (EmptyState::Unreachable | EmptyState::OnlyUnfit { .. })) => {
            Some(empty.text(tr))
        }
        Some(_) => Some(tr.t(page::NO_EXTENSION)),
        None => input
            .found
            .narrowed_to_nothing
            .then(|| tr.t(page::NO_EXTENSION)),
    }
}

fn has_something(input: &ShelfInput<'_>) -> bool {
    let is_asked = has_words(input) || input.kind.is_some();
    let is_known =
        input.is_library_read && matches!(input.section, ExtensionsSection::Installed(_));
    is_asked || !is_known || !kept_cards(input).is_empty()
}

fn link_to_all(
    count: usize,
    title: &str,
    tr: &Translator,
) -> Option<String> {
    let named = Params::count(count).with("extensions", title.to_lowercase());
    (count > MOST_SHOWN).then(|| tr.t_with(page::ALL_EXTENSIONS, &named))
}

impl ExtensionShelf {
    pub fn of(
        input: &ShelfInput<'_>,
        tr: &Translator,
    ) -> Self {
        let title = SettingsSection::Extensions.title(input.accepts, tr);
        let search = Params::new()
            .with("app", input.name)
            .with("extensions", title.to_lowercase());
        let has_words = has_words(input);
        let cards = match has_words {
            true => found_cards(input),
            false => kept_cards(input),
        };
        let tabs = tabs(input, tr);
        let chosen = tabs
            .iter()
            .position(|tab| tab.kind.as_deref() == input.kind);
        Self {
            is_shown: has_something(input),
            placeholder: tr.t_with(page::SEARCH_EXTENSIONS, &search),
            line: said_of_nothing(input, tr).filter(|_| cards.is_empty()),
            link: link_to_all(count_of_all(input).max(cards.len()), &title, tr),
            cards: cards
                .into_iter()
                .take(MOST_SHOWN)
                .map(|card| TileInput {
                    page_of: Some(input.app.into()),
                    ..card
                })
                .collect(),
            chosen: chosen.unwrap_or_default(),
            title,
            tabs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AcceptedType, ArrowEntry, ArrowState, Extends, SearchEntry};
    use crate::library::ListedArrow;
    use crate::search::{offered_facets, FacetColumn, ResultsModel, Selection};

    const APP: &str = "github.com/acme/editor@stable";

    fn kinds() -> Vec<AcceptedType> {
        [("theme", "Themes"), ("tool", "Tools")]
            .map(|(key, plural)| AcceptedType {
                key: key.into(),
                plural: plural.into(),
                ..AcceptedType::default()
            })
            .into()
    }

    fn row(
        name: &str,
        state: ArrowState,
    ) -> ArrowEntry {
        ArrowEntry {
            namespace: format!("github.com/acme/{name}@stable"),
            name: name.into(),
            state,
            ..ArrowEntry::default()
        }
    }

    fn library() -> ExtensionsSection {
        let mut kinds = kinds().into_iter();
        let mut group = |rows| ExtensionGroup {
            kind: kinds.next().unwrap(),
            rows,
        };
        ExtensionsSection::Installed(vec![
            group(vec![row("light", ArrowState::Absent)]),
            group(vec![row("lint", ArrowState::Ready)]),
        ])
    }

    fn found(names: &[&str]) -> ResultsModel {
        let answer: Vec<SearchEntry> = names
            .iter()
            .map(|name| SearchEntry {
                namespace: format!("github.com/acme/{name}"),
                name: (*name).into(),
                extends: Some(Extends {
                    namespace: "github.com/acme/editor".into(),
                    extension_type: "tool".into(),
                }),
                ..SearchEntry::default()
            })
            .collect();
        ResultsModel {
            network: answer
                .iter()
                .map(|found| ListedArrow::of(found.clone(), &[]))
                .collect(),
            facets: FacetColumn {
                types: offered_facets(&answer, &kinds(), &[], &Selection::default()).types,
                ..FacetColumn::default()
            },
            answer,
            ..ResultsModel::default()
        }
    }

    fn shelf(
        section: &ExtensionsSection,
        words: &str,
        kind: Option<&str>,
        found: &ResultsModel,
    ) -> ExtensionShelf {
        let input = ShelfInput {
            app: APP,
            name: "Editor",
            accepts: &kinds(),
            is_library_read: true,
            section,
            words,
            kind,
            found,
        };
        ExtensionShelf::of(&input, &Translator::default())
    }

    fn names(shelf: &ExtensionShelf) -> Vec<&str> {
        shelf.cards.iter().map(|card| card.name.as_str()).collect()
    }

    fn counts(shelf: &ExtensionShelf) -> Vec<(&str, usize)> {
        let tabs = shelf.tabs.iter();
        tabs.map(|tab| (tab.label.as_str(), tab.count)).collect()
    }

    #[test]
    fn what_is_installed_comes_first_and_a_kind_narrows_it() {
        let nothing = ResultsModel::default();
        let all = shelf(&library(), "", None, &nothing);
        assert_eq!(names(&all), ["lint", "light"]);
        assert_eq!(counts(&all), [("All", 2), ("Themes", 1), ("Tools", 1)]);
        assert!(all
            .cards
            .iter()
            .all(|card| card.page_of.as_deref() == Some(APP)));
        assert_eq!((all.line, &all.link), (None, &None));
        let themes = shelf(&library(), " ", Some("theme"), &nothing);
        assert_eq!((names(&themes), themes.chosen), (vec!["light"], 1));
    }

    #[test]
    fn typing_shows_the_first_that_were_found_and_leads_on() {
        let found = found(&["a", "b", "c", "d"]);
        let search = ExtensionsSection::Search;
        for section in [&library(), &search] {
            let typed = shelf(section, "lint", None, &found);
            assert_eq!(names(&typed), ["a", "b", "c"]);
            assert_eq!(counts(&typed), [("All", 4), ("Themes", 0), ("Tools", 4)]);
            assert_eq!(typed.line, None);
            assert_eq!(typed.link.as_deref(), Some("All 4 extensions"));
        }
    }

    #[test]
    fn more_than_three_installed_lead_on_to_all_of_a_kind() {
        let rows = |names: &[&str]| {
            names
                .iter()
                .map(|name| row(name, ArrowState::Ready))
                .collect()
        };
        let mut kinds = kinds().into_iter();
        let mut group = |names: &[&str]| ExtensionGroup {
            kind: kinds.next().unwrap(),
            rows: rows(names),
        };
        let section =
            ExtensionsSection::Installed(vec![group(&["a", "b", "c", "d"]), group(&["e"])]);
        let nothing = ResultsModel::default();
        for (kind, shown, link) in [
            (None, 3, Some("All 5 extensions")),
            (Some("theme"), 3, Some("All 5 extensions")),
            (Some("tool"), 1, Some("All 5 extensions")),
        ] {
            let shelf = shelf(&section, "", kind, &nothing);
            assert_eq!(
                (shelf.cards.len(), shelf.link.as_deref()),
                (shown, link),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn an_app_that_is_not_installed_lists_nothing_until_something_is_typed() {
        let search = ExtensionsSection::Search;
        let shown = shelf(&search, "", None, &found(&["a"]));
        assert_eq!(counts(&shown), [("All", 0), ("Themes", 0), ("Tools", 0)]);
        assert_eq!(
            ExtensionShelf {
                tabs: Vec::new(),
                ..shown
            },
            ExtensionShelf {
                is_shown: true,
                title: "Extensions".into(),
                placeholder: "Search Editor extensions".into(),
                ..ExtensionShelf::default()
            }
        );
    }

    #[test]
    fn an_app_without_extensions_is_silent_until_something_is_asked() {
        let empty = kinds().into_iter().map(|kind| ExtensionGroup {
            kind,
            rows: Vec::new(),
        });
        let section = ExtensionsSection::Installed(empty.collect());
        let (accepts, found) = (kinds(), ResultsModel::default());
        let cases = [
            (true, "", None, false, Some(page::NO_EXTENSION)),
            (true, "", Some("theme"), true, Some(page::NO_EXTENSION)),
            (true, "zz", None, true, None),
            (false, "", None, true, Some(page::NO_EXTENSION)),
        ];
        for (is_library_read, words, kind, is_shown, line) in cases {
            let input = ShelfInput {
                app: APP,
                name: "Editor",
                accepts: &accepts,
                is_library_read,
                section: &section,
                words,
                kind,
                found: &found,
            };
            let shelf = ExtensionShelf::of(&input, &Translator::default());
            let line = line.map(|line| Translator::default().t(line));
            let seen = (shelf.is_shown, shelf.line.clone(), shelf.cards.len());
            assert_eq!(seen, (is_shown, line, 0), "{words} {kind:?}");
            assert_eq!(counts(&shelf), [("All", 0), ("Themes", 0), ("Tools", 0)]);
        }
        let with_some = shelf(&library(), "", None, &found);
        assert!(with_some.is_shown);
    }

    #[test]
    fn nothing_found_is_said_once_the_search_has_ended() {
        let narrowed = ResultsModel {
            narrowed_to_nothing: true,
            ..ResultsModel::default()
        };
        let ended = |empty| ResultsModel {
            empty,
            ..ResultsModel::default()
        };
        let tr = Translator::default();
        let no_extension = Some(tr.t(page::NO_EXTENSION));
        let unfit = EmptyState::OnlyUnfit {
            platform: "linux/amd64".into(),
        };
        let narrowed_to_unfit = ResultsModel {
            empty: Some(unfit.clone()),
            ..narrowed.clone()
        };
        for (found, line) in [
            (ended(None), None),
            (narrowed, no_extension.clone()),
            (ended(Some(EmptyState::EmptyEverywhere)), no_extension),
            (
                ended(Some(EmptyState::Unreachable)),
                Some(EmptyState::Unreachable.text(&tr)),
            ),
            (ended(Some(unfit.clone())), Some(unfit.text(&tr))),
            (narrowed_to_unfit, Some(unfit.text(&tr))),
        ] {
            let shown = shelf(&library(), "zz", None, &found);
            assert_eq!((shown.line, shown.link), (line, None));
        }
    }
}
