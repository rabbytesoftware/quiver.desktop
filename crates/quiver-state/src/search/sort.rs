use crate::domain::SearchEntry;
use crate::i18n::{en::search, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SortKey {
    #[default]
    Relevance,
    Name,
    Stars,
}

pub const SORT_KEYS: [SortKey; 3] = [SortKey::Relevance, SortKey::Name, SortKey::Stars];
pub const DEFAULT_SORT: SortKey = SortKey::Relevance;

impl SortKey {
    pub fn label(self) -> Key {
        match self {
            Self::Relevance => search::SORT_RELEVANCE,
            Self::Name => search::SORT_NAME,
            Self::Stars => search::SORT_STARS,
        }
    }
}

fn by_name(
    a: &SearchEntry,
    b: &SearchEntry,
) -> std::cmp::Ordering {
    a.name
        .to_lowercase()
        .cmp(&b.name.to_lowercase())
        .then_with(|| a.name.cmp(&b.name))
}

pub fn sort_entries(
    entries: &[SearchEntry],
    sort: SortKey,
) -> Vec<SearchEntry> {
    let mut sorted = entries.to_vec();
    match sort {
        SortKey::Relevance => {}
        SortKey::Name => sorted.sort_by(by_name),
        SortKey::Stars => sorted.sort_by_key(|a| std::cmp::Reverse(a.stars)),
    }
    sorted
}

#[cfg(test)]
mod tests {
    use super::super::relevance::fixtures::entry;
    use super::*;

    fn entries() -> Vec<SearchEntry> {
        [("Velocity", 12), ("Paper", 900), ("geyser", 40)]
            .into_iter()
            .map(|(name, stars)| SearchEntry {
                stars: Some(stars),
                ..entry(&format!("github.com/x/{name}"), name)
            })
            .collect()
    }

    fn names(entries: &[SearchEntry]) -> Vec<&str> {
        entries.iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn relevance_is_the_order_core_ranked() {
        assert_eq!(
            names(&sort_entries(&entries(), SortKey::Relevance)),
            ["Velocity", "Paper", "geyser"]
        );
    }

    #[test]
    fn name_sorts_case_insensitively_not_by_code_point() {
        assert_eq!(
            names(&sort_entries(&entries(), SortKey::Name)),
            ["geyser", "Paper", "Velocity"]
        );
    }

    #[test]
    fn an_arrow_without_known_stars_comes_after_one_that_has_none() {
        let entries: Vec<SearchEntry> = [("unknown", None), ("zero", Some(0)), ("one", Some(1))]
            .into_iter()
            .map(|(name, stars)| SearchEntry {
                stars,
                ..entry(name, name)
            })
            .collect();
        assert_eq!(
            names(&sort_entries(&entries, SortKey::Stars)),
            ["one", "zero", "unknown"]
        );
    }

    #[test]
    fn stars_sort_descending_and_do_not_mutate_the_input() {
        let input = entries();
        let sorted = sort_entries(&input, SortKey::Stars);
        assert_eq!(
            sorted.iter().map(|e| e.stars).collect::<Vec<_>>(),
            [Some(900), Some(40), Some(12)]
        );
        assert_eq!(names(&input), ["Velocity", "Paper", "geyser"]);
    }
}
