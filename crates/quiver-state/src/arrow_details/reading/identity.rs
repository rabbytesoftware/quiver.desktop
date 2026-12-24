use crate::extensions::version_shown;
use crate::store::{ArrowStore, CatalogStatus};

const MOST_REPLACEMENTS: usize = 16;

pub fn became(
    arrows: &ArrowStore,
    before: &str,
    now: &str,
) -> bool {
    let next = |current: &String| arrows.successor(current);
    std::iter::successors(Some(before.to_string()), next)
        .take(MOST_REPLACEMENTS)
        .any(|version| version == now)
}

pub fn identity_of(
    arrows: &ArrowStore,
    asked: &str,
) -> String {
    let mut current = asked.to_string();
    for _ in 0..MOST_REPLACEMENTS {
        if arrows.entry(&current).is_some() {
            return current;
        }
        let Some(next) = arrows.successor(&current) else {
            break;
        };
        current = next;
    }
    let entries = arrows.entries();
    version_shown(&entries, &current).map_or(current.clone(), |entry| entry.namespace.clone())
}

pub fn is_in_the_library(
    arrows: &ArrowStore,
    asked: &str,
) -> bool {
    arrows.entry(&identity_of(arrows, asked)).is_some()
}

pub fn is_out_of_the_library(
    arrows: &ArrowStore,
    asked: &str,
) -> bool {
    let is_known = arrows.catalog() == CatalogStatus::Ready;
    is_known && !is_in_the_library(arrows, asked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::ArrowCatalogRecord;

    #[test]
    fn an_arrow_is_out_only_once_the_library_is_read_and_has_neither_it_nor_what_it_became() {
        let row = |namespace: &str| ArrowCatalogRecord {
            namespace: namespace.into(),
            ..ArrowCatalogRecord::default()
        };
        let arrows = ArrowStore::default();
        let place = || {
            let asked = "game@v1";
            let is_in = is_in_the_library(&arrows, asked);
            (is_in, is_out_of_the_library(&arrows, asked))
        };
        assert_eq!(place(), (false, false));
        arrows.set_catalog(&[row("game@v1")]);
        assert_eq!(place(), (true, false));
        arrows.follow_replacement("game@v1", "game@v2");
        arrows.set_catalog(&[row("game@v2")]);
        assert_eq!(place(), (true, false));
        arrows.set_catalog(&[row("tool@v1")]);
        assert_eq!(place(), (false, true));
    }

    #[test]
    fn a_version_becomes_only_what_replaced_it() {
        let arrows = ArrowStore::default();
        arrows.follow_replacement("game@v1", "game@v2");
        arrows.follow_replacement("game@v2", "game@v3");
        for (before, now, expected) in [
            ("game@v1", "game@v1", true),
            ("game@v1", "game@v3", true),
            ("game@v3", "game@v1", false),
            ("game@v2", "game@nightly", false),
        ] {
            assert_eq!(became(&arrows, before, now), expected, "{before} {now}");
        }
    }
}
