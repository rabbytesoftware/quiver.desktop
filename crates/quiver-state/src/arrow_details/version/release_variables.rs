use crate::i18n::{en::arrow, Key, Params, Translator};
use crate::namespace::bare_namespace;

pub use super::release_failure::ReleaseFailure;
pub use super::release_resolve_error_kind::ReleaseResolveErrorKind;

pub const RELEASE_ASSET_URL: &str = "QUIVER_RELEASE_ASSET_URL";
pub const RELEASE_CHECKSUM: &str = "QUIVER_RELEASE_CHECKSUM";
pub const RELEASE_VARIABLE_NAMES: [&str; 2] = [RELEASE_ASSET_URL, RELEASE_CHECKSUM];

pub const QUIVER_DESKTOP_NAMESPACE: &str = "github.com/rabbytesoftware/quiver.desktop";

pub fn is_self_arrow(namespace: &str) -> bool {
    bare_namespace(namespace) == QUIVER_DESKTOP_NAMESPACE
}

pub fn install_tag_for(resolved_ref: &str) -> Option<&str> {
    (!resolved_ref.is_empty()).then_some(resolved_ref)
}

pub fn release_error_message_key(kind: &str) -> Key {
    match ReleaseResolveErrorKind::parse(kind) {
        Some(ReleaseResolveErrorKind::Offline) => arrow::RELEASE_OFFLINE,
        Some(ReleaseResolveErrorKind::RateLimited) => arrow::RELEASE_RATE_LIMITED,
        Some(ReleaseResolveErrorKind::NoRelease) => arrow::RELEASE_NO_RELEASE,
        Some(ReleaseResolveErrorKind::NoAsset) => arrow::RELEASE_NO_ASSET,
        Some(ReleaseResolveErrorKind::UnsupportedPlatform) => arrow::RELEASE_UNSUPPORTED_PLATFORM,
        Some(ReleaseResolveErrorKind::Unverifiable) => arrow::RELEASE_UNVERIFIABLE,
        Some(ReleaseResolveErrorKind::NothingAhead) => arrow::RELEASE_NOTHING_AHEAD,
        Some(ReleaseResolveErrorKind::Http | ReleaseResolveErrorKind::Malformed) | None => {
            arrow::RELEASE_UNAVAILABLE
        }
    }
}

fn message_key_for_a_host(kind: ReleaseResolveErrorKind) -> Option<Key> {
    match kind {
        ReleaseResolveErrorKind::NoAsset => Some(arrow::RELEASE_NO_ASSET_FOR_HOST),
        ReleaseResolveErrorKind::UnsupportedPlatform => Some(arrow::RELEASE_UNSUPPORTED_HOST),
        _ => None,
    }
}

pub fn release_error_text(
    kind: ReleaseResolveErrorKind,
    other_host: Option<&str>,
    tr: &Translator,
) -> String {
    let named = other_host.zip(message_key_for_a_host(kind));
    let Some((host, key)) = named else {
        return tr.t(release_error_message_key(kind.wire()));
    };
    tr.t_with(key, &Params::new().with("host", host))
}

pub fn release_variables(
    asset_name: &str,
    asset_tag: &str,
    url: &str,
    checksum: &str,
) -> Result<Vec<(String, String)>, ReleaseFailure> {
    if checksum.is_empty() {
        return Err(ReleaseFailure {
            kind: ReleaseResolveErrorKind::Unverifiable,
            detail: format!(
                "{asset_name} ({asset_tag}) has no published sha256 digest or checksum manifest"
            ),
        });
    }
    Ok(vec![
        (RELEASE_ASSET_URL.into(), url.into()),
        (RELEASE_CHECKSUM.into(), checksum.into()),
    ])
}

pub fn update_target(
    namespace: &str,
    available_ref: Option<&str>,
) -> Result<String, ReleaseFailure> {
    available_ref
        .filter(|r| !r.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| ReleaseFailure {
            kind: ReleaseResolveErrorKind::NothingAhead,
            detail: format!("{namespace} has nothing newer to update to"),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_kinds_round_trip() {
        for kind in [
            "offline",
            "rate_limited",
            "no_release",
            "http",
            "malformed",
            "no_asset",
            "unsupported_platform",
            "unverifiable",
            "nothing_ahead",
        ] {
            assert_eq!(ReleaseResolveErrorKind::parse(kind).unwrap().wire(), kind);
        }
    }

    #[test]
    fn self_arrow_ignores_the_selector() {
        assert!(is_self_arrow("github.com/rabbytesoftware/quiver.desktop"));
        assert!(is_self_arrow(
            "github.com/rabbytesoftware/quiver.desktop@stable"
        ));
        assert!(!is_self_arrow(
            "github.com/rabbytesoftware/quiver.core@stable"
        ));
        assert!(!is_self_arrow("github.com/rabbyte/caddy"));
    }

    #[test]
    fn install_tag_is_the_resolved_ref_or_nothing() {
        assert_eq!(install_tag_for("v1.2.0"), Some("v1.2.0"));
        assert_eq!(install_tag_for(""), None);
    }

    #[test]
    fn every_error_kind_has_a_sentence_and_unknown_ones_fall_back() {
        assert_eq!(release_error_message_key("offline"), arrow::RELEASE_OFFLINE);
        assert_eq!(
            release_error_message_key("rate_limited"),
            arrow::RELEASE_RATE_LIMITED
        );
        assert_eq!(
            release_error_message_key("http"),
            arrow::RELEASE_UNAVAILABLE
        );
        assert_eq!(
            release_error_message_key("malformed"),
            arrow::RELEASE_UNAVAILABLE
        );
        assert_eq!(
            release_error_message_key("from-the-future"),
            arrow::RELEASE_UNAVAILABLE
        );
    }

    #[test]
    fn a_missing_file_names_the_host_when_it_is_another_one() {
        use ReleaseResolveErrorKind::{NoAsset, Offline, UnsupportedPlatform};
        let tr = Translator::default();
        for (kind, host, text) in [
            (
                NoAsset,
                None,
                "This Quiver release doesn't include a download for this computer.",
            ),
            (
                NoAsset,
                Some("Lab"),
                "This Quiver release doesn't include a download for Lab.",
            ),
            (
                UnsupportedPlatform,
                None,
                "Quiver does not publish a download for this kind of computer.",
            ),
            (
                UnsupportedPlatform,
                Some("Lab"),
                "Quiver does not publish a download for Lab.",
            ),
        ] {
            assert_eq!(release_error_text(kind, host, &tr), text);
        }
        let offline = |host| release_error_text(Offline, host, &tr);
        assert_eq!(offline(Some("Lab")), offline(None));
    }

    #[test]
    fn a_release_without_a_checksum_is_unverifiable() {
        let err = release_variables("quiver.tgz", "v1", "https://x/q.tgz", "").unwrap_err();
        assert_eq!(err.kind, ReleaseResolveErrorKind::Unverifiable);
        assert!(err.detail.contains("quiver.tgz (v1)"));
        let ok = release_variables("q", "v1", "https://x", "abc").unwrap();
        assert_eq!(
            ok[0],
            (RELEASE_ASSET_URL.to_owned(), "https://x".to_owned())
        );
        assert_eq!(ok[1], (RELEASE_CHECKSUM.to_owned(), "abc".to_owned()));
    }

    #[test]
    fn updating_with_nothing_ahead_is_refused() {
        let err = update_target("ns", None).unwrap_err();
        assert_eq!(err.kind, ReleaseResolveErrorKind::NothingAhead);
        assert_eq!(update_target("ns", Some("v2")).unwrap(), "v2");
    }
}
