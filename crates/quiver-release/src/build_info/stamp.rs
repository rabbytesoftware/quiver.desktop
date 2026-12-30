use serde::Serialize;

use super::pull_request_build::PullRequestBuild;
use super::release_number::{is_count, is_release_number};

const BAKED_COMMIT: Option<&str> = option_env!("QUIVER_DESKTOP_BUILD_COMMIT");
const BAKED_EPOCH: Option<&str> = option_env!("QUIVER_DESKTOP_BUILD_EPOCH");
const BAKED_LABEL: Option<&str> = option_env!("QUIVER_DESKTOP_BUILD_LABEL");

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuildStamp {
    pub commit: Option<String>,
    pub built_at: Option<u64>,
    pub label: Option<String>,
}

const COMMIT_DIGITS: usize = 40;

pub(super) fn valid_commit(candidate: &str) -> Option<&str> {
    let commit = candidate.trim();
    let is_lower_hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
    let is_whole = commit.len() == COMMIT_DIGITS && commit.bytes().all(is_lower_hex);
    is_whole.then_some(commit)
}

fn valid_label(candidate: &str) -> Option<&str> {
    let label = candidate.trim();
    let (channel, rest) = label.split_once('-')?;
    let is_valid = match channel {
        "stable" => is_release_number(rest),
        "beta" | "hotfix" => is_built_again(rest) || is_release_number(rest),
        "pr" => PullRequestBuild::read(label).is_some(),
        _ => false,
    };
    is_valid.then_some(label)
}

fn is_built_again(rest: &str) -> bool {
    let counted = rest.rsplit_once('-');
    counted.is_some_and(|(number, count)| is_release_number(number) && is_count(count))
}

fn resolve_stamp(
    commit: Option<&str>,
    epoch: Option<&str>,
    label: Option<&str>,
) -> BuildStamp {
    BuildStamp {
        commit: commit.and_then(valid_commit).map(str::to_owned),
        built_at: epoch.and_then(|e| e.trim().parse().ok()),
        label: label.and_then(valid_label).map(str::to_owned),
    }
}

pub fn build_stamp() -> BuildStamp {
    resolve_stamp(BAKED_COMMIT, BAKED_EPOCH, BAKED_LABEL)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "9dd0b183177a64ec71a2672d1cd7cf0c70bb4877";

    #[test]
    fn a_full_lower_case_commit_is_kept() {
        assert_eq!(
            resolve_stamp(Some(SHA), None, None).commit.as_deref(),
            Some(SHA)
        );
    }

    #[test]
    fn a_malformed_commit_is_dropped() {
        for bad in [
            "",
            "9dd0b18",
            &SHA.to_uppercase(),
            &format!("{SHA}0"),
            "zzzz0183177a64ec71a2672d1cd7cf0c70bb4877",
        ] {
            assert_eq!(resolve_stamp(Some(bad), None, None).commit, None, "{bad:?}");
        }
    }

    #[test]
    fn the_build_time_is_unix_seconds_or_nothing() {
        assert_eq!(
            resolve_stamp(None, Some("1791136800"), None).built_at,
            Some(1_791_136_800)
        );
        assert_eq!(resolve_stamp(None, Some(" 12 "), None).built_at, Some(12));
        for bad in ["", "soon", "-1", "1.5", "2026-10-04"] {
            assert_eq!(
                resolve_stamp(None, Some(bad), None).built_at,
                None,
                "{bad:?}"
            );
        }
    }

    #[test]
    fn the_label_of_a_release_and_of_a_pull_request_is_kept() {
        for ok in [
            "stable-26.5",
            "stable-26.5.1",
            "beta-26.5",
            "beta-26.5-4",
            "beta-2026-09-27",
            "beta-2026-09-27-1",
            "hotfix-26.5.1",
            "hotfix-26.5.1-2",
            "stable-2026-10-13",
            "stable-2026-10-13.1",
            "beta-2026-10-13",
            "hotfix-2026-09-27.1",
            "hotfix-2026-09-27.1-1",
            &format!("pr-326-{SHA}"),
        ] {
            assert_eq!(
                resolve_stamp(None, None, Some(ok)).label.as_deref(),
                Some(ok),
                "{ok}"
            );
        }
    }

    #[test]
    fn any_other_label_is_dropped() {
        for bad in [
            "",
            "nightly-rolling",
            "nightly-latest",
            "develop",
            "stable-",
            "stable-26",
            "stable-26.5.1.2",
            "beta-",
            "beta-26.5-",
            "beta-26.5-x",
            "beta-26.5-1-2",
            "Beta-26.5",
            "stable-2026-10-13-1",
            "stable-2026-10-13-598-g42d87f0",
            "beta-2026-13-01",
            "v26.5",
            "pr-326",
        ] {
            assert_eq!(resolve_stamp(None, None, Some(bad)).label, None, "{bad:?}");
        }
    }

    #[test]
    fn this_test_build_carries_no_release_label() {
        assert_eq!(build_stamp().label, None);
    }
}
