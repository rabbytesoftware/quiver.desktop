mod namespace_target;
mod target_kind;

pub use namespace_target::NamespaceTarget;
pub use target_kind::TargetKind;

use crate::domain::SearchEntry;
use crate::namespace::bare_namespace;

const LEAST_PARTS: usize = 3;

pub fn looks_like_namespace(input: &str) -> bool {
    let input = input.trim();
    if input.is_empty() || input.chars().any(char::is_whitespace) {
        return false;
    }
    input.split('/').filter(|part| !part.is_empty()).count() >= LEAST_PARTS
        && !input.starts_with('/')
        && !input.ends_with('/')
        && !input.contains("//")
}

pub fn is_address_of(
    words: &str,
    found: &SearchEntry,
) -> bool {
    let [typed, own] = [words.trim(), &found.namespace].map(bare_namespace);
    looks_like_namespace(words) && typed.eq_ignore_ascii_case(own)
}

pub fn should_check_collection(namespace: &str) -> bool {
    !namespace.contains('@')
}

pub fn pick_target(
    namespace: &str,
    is_collection: bool,
    is_arrow: bool,
) -> Option<NamespaceTarget> {
    let kind = match (is_collection, is_arrow) {
        (true, _) => TargetKind::Collection,
        (false, true) => TargetKind::Arrow,
        (false, false) => return None,
    };
    let namespace = namespace.trim().to_owned();
    Some(NamespaceTarget { kind, namespace })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::relevance::fixtures::entry;

    #[test]
    fn only_a_namespace_shaped_input_is_worth_two_round_trips() {
        for yes in [
            "github.com/rabbyte/minecraft",
            "github.com/rabbyte/minecraft@v1",
            "github.com/a/b/auid",
            " github.com/a/b ",
        ] {
            assert!(looks_like_namespace(yes), "{yes}");
        }
        for no in [
            "",
            "minecraft",
            "rabbyte/minecraft",
            "two words",
            "github.com/a b/c",
            "/a/b/c",
            "a//b",
            "a/b/",
            "github.com/a/",
        ] {
            assert!(!looks_like_namespace(no), "{no:?}");
        }
    }

    #[test]
    fn an_address_typed_in_full_names_its_arrow_and_a_part_of_it_does_not() {
        let found = entry("github.com/ppy/osu", "osu!");
        for (words, expected) in [
            ("github.com/ppy/osu", true),
            (" GitHub.com/ppy/osu@stable ", true),
            ("github.com/ppy", false),
            ("github.com/ppy/osu-web", false),
            ("osu", false),
        ] {
            assert_eq!(is_address_of(words, &found), expected, "{words}");
        }
    }

    #[test]
    fn a_versioned_namespace_is_never_asked_of_the_collection_endpoint() {
        assert!(should_check_collection("github.com/a/b"));
        assert!(!should_check_collection("github.com/a/b@v1"));
    }

    #[test]
    fn a_collection_wins_a_namespace_that_names_both() {
        let both = pick_target(" github.com/a/b ", true, true).unwrap();
        assert_eq!(
            (both.kind, both.namespace.as_str()),
            (TargetKind::Collection, "github.com/a/b")
        );
        assert_eq!(
            pick_target("x", false, true).unwrap().kind,
            TargetKind::Arrow
        );
        assert_eq!(pick_target("x", false, false), None);
    }
}
