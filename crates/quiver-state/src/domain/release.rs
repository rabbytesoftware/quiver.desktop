/// Quiver's own arrow namespace, refless: the one whose release assets this app can resolve, and
/// the one it announces itself under on every daemon connection.
pub const QUIVER_DESKTOP_NAMESPACE: &str = "github.com/rabbytesoftware/quiver.desktop";

/// quiver.core's own arrow namespace, refless -- the daemon self-registers under this exactly like
/// any other catalogued arrow, which is what lets its self-update channel be read via the ordinary
/// `GET /v0/arrow/:ns/channels`.
pub const QUIVER_CORE_NAMESPACE: &str = "github.com/rabbytesoftware/quiver.core";

/// Whether `namespace` is one of Quiver's own two self-registered components. Refs are stripped
/// since a catalog entry's namespace carries one while a search result's does not.
///
/// Deliberately separate from the self-update `is_self_arrow` of arrow-details: that one must never
/// also match quiver.core. This is for the unrelated "hide Quiver's own rows from listings" preference.
pub fn is_quiver_own_component(namespace: &str) -> bool {
    let bare = crate::namespace::bare_namespace(namespace);
    bare == QUIVER_DESKTOP_NAMESPACE || bare == QUIVER_CORE_NAMESPACE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_component_matches_bare_and_with_ref() {
        assert!(is_quiver_own_component(QUIVER_DESKTOP_NAMESPACE));
        assert!(is_quiver_own_component(&format!(
            "{QUIVER_DESKTOP_NAMESPACE}@stable-1.0"
        )));
        assert!(is_quiver_own_component(QUIVER_CORE_NAMESPACE));
        assert!(is_quiver_own_component(&format!(
            "{QUIVER_CORE_NAMESPACE}@v1.0.0"
        )));
    }

    #[test]
    fn own_component_rejects_unrelated_and_substring_matches() {
        assert!(!is_quiver_own_component(
            "github.com/rabbyte/minecraft@v1.21.4"
        ));
        assert!(!is_quiver_own_component(
            "github.com/rabbytesoftware/quiver.core-extra"
        ));
    }
}
