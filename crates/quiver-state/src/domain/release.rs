pub const QUIVER_DESKTOP_NAMESPACE: &str = "github.com/rabbytesoftware/quiver.desktop";

pub const QUIVER_CORE_NAMESPACE: &str = "github.com/rabbytesoftware/quiver.core";

pub fn is_quiver_own_component(namespace: &str) -> bool {
    let bare = crate::namespace::bare_namespace(namespace);
    bare == QUIVER_DESKTOP_NAMESPACE || bare == QUIVER_CORE_NAMESPACE
}

pub fn is_quiver_core(namespace: &str) -> bool {
    crate::namespace::bare_namespace(namespace) == QUIVER_CORE_NAMESPACE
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
