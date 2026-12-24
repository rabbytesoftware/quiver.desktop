use crate::extensions::version_shown;
use crate::store::ArrowStore;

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

#[cfg(test)]
mod tests {
    use super::*;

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
