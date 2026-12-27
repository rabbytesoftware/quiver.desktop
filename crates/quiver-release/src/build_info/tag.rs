use super::release_number::is_release_number;

const BAKED_TAG: Option<&str> = option_env!("QUIVER_DESKTOP_BUILD_TAG");

fn is_release_tag(candidate: &str) -> bool {
    let number = candidate.strip_prefix("stable-");
    number.is_some_and(is_release_number)
}

pub(crate) fn resolve_tag(baked: Option<&str>) -> Option<&str> {
    let tag = baked?.trim();
    is_release_tag(tag).then_some(tag)
}

pub fn release_tag() -> Option<&'static str> {
    resolve_tag(BAKED_TAG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_untagged_build_reports_no_tag() {
        assert_eq!(resolve_tag(None), None);
    }

    #[test]
    fn a_release_build_reports_the_tag_it_was_cut_from() {
        assert_eq!(resolve_tag(Some("stable-26.5")), Some("stable-26.5"));
        assert_eq!(resolve_tag(Some("stable-26.5.1")), Some("stable-26.5.1"));
        assert_eq!(resolve_tag(Some("stable-0.1.12")), Some("stable-0.1.12"));
        for dated in ["stable-2026-10-13", "stable-2026-10-13.1"] {
            assert_eq!(resolve_tag(Some(dated)), Some(dated));
        }
    }

    #[test]
    fn surrounding_whitespace_is_not_part_of_the_tag() {
        assert_eq!(resolve_tag(Some("  stable-26.5\n")), Some("stable-26.5"));
    }

    #[test]
    fn an_empty_value_is_the_same_as_no_value() {
        assert_eq!(resolve_tag(Some("")), None);
        assert_eq!(resolve_tag(Some("   ")), None);
    }

    #[test]
    fn the_product_version_is_not_a_release_tag() {
        assert_eq!(resolve_tag(Some("0.1.0")), None);
        assert_eq!(resolve_tag(Some("v0.1.0")), None);
    }

    #[test]
    fn a_commit_past_a_tag_is_not_a_release_tag() {
        assert_eq!(resolve_tag(Some("stable-26.5-3-gabc1234")), None);
        assert_eq!(resolve_tag(Some("stable-26.5.1-1-gdeadbee")), None);
        assert_eq!(resolve_tag(Some("stable-2026-10-13-598-g42d87f0")), None);
    }

    #[test]
    fn only_stable_tags_count() {
        for other in [
            "beta-26.6",
            "beta-26.6-2",
            "beta-2026-10-13",
            "hotfix-26.5.1",
            "hotfix-2026-10-13.1",
            "nightly-rolling",
            "nightly-latest",
            "develop",
            "master",
        ] {
            assert_eq!(resolve_tag(Some(other)), None, "{other} must not stamp");
        }
    }

    #[test]
    fn a_malformed_stable_tag_is_rejected() {
        for malformed in [
            "stable-",
            "stable-26",
            "stable-26.5.1.2",
            "stable-26.x",
            "stable-26..5",
            "stable-26.5 rc1",
            "Stable-26.5",
            "stable-26.5.1a",
            "stable-2026-13-01",
            "stable-2026-10-32",
            "stable-2026-10-13-1",
        ] {
            assert_eq!(
                resolve_tag(Some(malformed)),
                None,
                "{malformed} must not stamp"
            );
        }
    }

    #[test]
    fn this_test_build_is_not_a_release_build() {
        assert_eq!(
            release_tag(),
            None,
            "a `cargo test` build is not cut from a release tag; if this fails, \
			 build.rs stamped a build it should not have (or QUIVER_DESKTOP_RELEASE_TAG \
			 is set in this shell)"
        );
    }
}
