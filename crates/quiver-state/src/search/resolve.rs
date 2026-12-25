#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetKind {
    Arrow,
    Collection,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NamespaceTarget {
    pub kind: TargetKind,
    pub namespace: String,
}

pub fn looks_like_namespace(input: &str) -> bool {
    let input = input.trim();
    if input.is_empty() || input.chars().any(char::is_whitespace) {
        return false;
    }
    input.split('/').filter(|part| !part.is_empty()).count() >= 3
        && !input.starts_with('/')
        && !input.ends_with('/')
        && !input.contains("//")
}

pub fn should_check_collection(namespace: &str) -> bool {
    !namespace.contains('@')
}

pub fn pick_target(
    namespace: &str,
    is_collection: bool,
    is_arrow: bool,
) -> Option<NamespaceTarget> {
    let namespace = namespace.trim().to_owned();
    if is_collection {
        Some(NamespaceTarget {
            kind: TargetKind::Collection,
            namespace,
        })
    } else if is_arrow {
        Some(NamespaceTarget {
            kind: TargetKind::Arrow,
            namespace,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
