//! Namespace identity helpers (`bare@selector`), shared by every layer.

/// A namespace split at its first `@`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceParts<'a> {
    pub head: &'a str,
    /// Empty, or the selector including its leading `@`.
    pub tail: &'a str,
}

/// Splits at the FIRST `@`, the way quiver.core's `BareNamespace()`/`Ref()`
/// do: a namespace path never carries one, while a selector may carry slashes
/// or a `*` glob, so everything after the first `@` is the selector, whole.
pub fn split_namespace(ns: &str) -> NamespaceParts<'_> {
    match ns.find('@') {
        Some(at) => NamespaceParts {
            head: &ns[..at],
            tail: &ns[at..],
        },
        None => NamespaceParts { head: ns, tail: "" },
    }
}

pub fn bare_namespace(ns: &str) -> &str {
    split_namespace(ns).head
}

/// The selector a catalog identity follows -- a channel, constraint, pinned ref or commit -- or `""` when refless.
pub fn selector_of(ns: &str) -> &str {
    split_namespace(ns).tail.get(1..).unwrap_or("")
}

pub fn is_row_of(
    row: &str,
    route: &str,
) -> bool {
    row == route || (!route.contains('@') && bare_namespace(row) == route)
}

pub fn is_same_arrow(
    one: &str,
    other: &str,
) -> bool {
    bare_namespace(one).eq_ignore_ascii_case(bare_namespace(other))
        && selector_of(one) == selector_of(other)
}

pub fn at_version(
    ns: &str,
    version: &str,
) -> String {
    match selector_of(ns) {
        "" => with_selector(ns, version),
        _ => ns.to_owned(),
    }
}

pub fn with_selector(
    ns: &str,
    selector: &str,
) -> String {
    let bare = bare_namespace(ns);
    if selector.is_empty() {
        bare.to_string()
    } else {
        format!("{bare}@{selector}")
    }
}

/// `encodeURIComponent`: everything but `A-Za-z0-9 - _ . ! ~ * ' ( )` is percent-encoded.
pub fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The whole namespace as ONE path segment: slashes in the path and in the selector alike are percent-encoded.
pub fn namespace_segment(ns: &str) -> String {
    encode_uri_component(ns)
}

pub fn name_in(namespace: &str) -> &str {
    let bare = bare_namespace(namespace);
    bare.rsplit('/').next().unwrap_or(bare)
}

pub fn owner_of(namespace: &str) -> &str {
    let parts: Vec<&str> = namespace.split('/').collect();
    if parts.len() > 2 {
        parts[parts.len() - 2]
    } else {
        parts[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_count_in_a_version_only() {
        const ROW: &str = "github.com/acme/game@Beta";
        for (other, expected) in [
            ("github.com/acme/game@Beta", true),
            ("GitHub.com/Acme/Game@Beta", true),
            ("github.com/acme/game@beta", false),
            ("github.com/acme/game", false),
            ("github.com/acme/games@Beta", false),
        ] {
            assert_eq!(is_same_arrow(ROW, other), expected, "{other}");
        }
    }

    #[test]
    fn the_name_is_the_last_part_without_the_selector() {
        assert_eq!(name_in("github.com/acme/game@feat/x"), "game");
        assert_eq!(name_in("game"), "game");
    }

    #[test]
    fn splits_at_the_first_at() {
        assert_eq!(
            split_namespace("a/b@feat/x@y"),
            NamespaceParts {
                head: "a/b",
                tail: "@feat/x@y"
            }
        );
        assert_eq!(
            split_namespace("a/b"),
            NamespaceParts {
                head: "a/b",
                tail: ""
            }
        );
    }

    #[test]
    fn selector_and_with_selector() {
        assert_eq!(selector_of("a/b@stable"), "stable");
        assert_eq!(selector_of("a/b"), "");
        assert_eq!(with_selector("a/b@old", "new"), "a/b@new");
        assert_eq!(with_selector("a/b@old", ""), "a/b");
    }

    #[test]
    fn segment_encodes_slashes_and_at_but_keeps_glob() {
        assert_eq!(
            namespace_segment("github.com/x/y@beta"),
            "github.com%2Fx%2Fy%40beta"
        );
        assert_eq!(
            namespace_segment("github.com/x/y@v1.*"),
            "github.com%2Fx%2Fy%40v1.*"
        );
        assert_eq!(
            namespace_segment("github.com/x/y@feat/x"),
            "github.com%2Fx%2Fy%40feat%2Fx"
        );
    }

    #[test]
    fn owner() {
        assert_eq!(owner_of("github.com/rabbyte/minecraft"), "rabbyte");
        assert_eq!(owner_of("solo"), "solo");
    }

    #[test]
    fn a_route_names_its_own_row_and_a_bare_one_any_version() {
        let row = "github.com/a/b@stable";
        for (route, named) in [
            ("github.com/a/b@stable", true),
            ("github.com/a/b", true),
            ("github.com/a/b@v2", false),
            ("github.com/a", false),
        ] {
            assert_eq!(is_row_of(row, route), named, "{route}");
        }
    }
}
