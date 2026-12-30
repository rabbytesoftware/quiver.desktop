use quiver_release::build_info::PullRequestBuild;

use super::release_version::ReleaseVersion;
use super::BuildChannel;
use crate::console::frames::parse_rfc3339_ms;
use crate::console::CoreVersions;
use crate::i18n::format::format_month_day_time;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BuildDescriptor {
    pub channel: BuildChannel,
    pub version: Option<String>,
    pub built_at_ms: Option<i64>,
}

impl BuildDescriptor {
    pub fn words(
        &self,
        offset_ms: fn(i64) -> i64,
    ) -> String {
        if let Some(build) = self.pull_request() {
            return build.to_string();
        }
        let detail = match self.channel {
            BuildChannel::Dev => None,
            BuildChannel::Nightly => self
                .built_at_ms
                .map(|at| format_month_day_time(at + offset_ms(at))),
            BuildChannel::Stable | BuildChannel::Beta | BuildChannel::Hotfix => self.release(),
        };
        let channel = self.channel.name();
        match detail {
            Some(detail) if detail.starts_with(channel) => detail,
            Some(detail) => format!("{channel} {detail}"),
            None => channel.to_owned(),
        }
    }

    fn pull_request(&self) -> Option<PullRequestBuild> {
        PullRequestBuild::read(self.version.as_deref()?)
    }

    fn release(&self) -> Option<String> {
        let label = self.version.as_deref()?.trim();
        match ReleaseVersion::read(label) {
            Some(version) => Some(version.to_string()),
            None => (!label.is_empty()).then(|| label.to_owned()),
        }
    }
}

impl From<&CoreVersions> for BuildDescriptor {
    fn from(core: &CoreVersions) -> Self {
        Self {
            channel: BuildChannel::of(&core.channel, &core.version),
            version: (!core.version.is_empty()).then(|| core.version.clone()),
            built_at_ms: parse_rfc3339_ms(&core.built_at),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILT_MS: i64 = 1_791_122_529_000;
    const HOUR_MS: i64 = 3_600_000;

    fn build(
        channel: BuildChannel,
        version: Option<&str>,
    ) -> BuildDescriptor {
        BuildDescriptor {
            channel,
            version: version.map(Into::into),
            built_at_ms: Some(BUILT_MS),
        }
    }

    #[test]
    fn a_release_says_its_version_and_a_rolling_build_when_it_was_built() {
        use BuildChannel::{Beta, Dev, Hotfix, Nightly, Stable};
        for (channel, version, expected) in [
            (Stable, Some("stable-26.5.1"), "stable 26.5.1"),
            (Stable, Some("stable-2026-10-13.1"), "stable 2026-10-13.1"),
            (Beta, Some("beta-26.5-4"), "beta 26.5 #4"),
            (Hotfix, Some("26.5-2"), "hotfix 26.5 #2"),
            (Beta, Some("weird"), "beta weird"),
            (Stable, None, "stable"),
            (
                Stable,
                Some("stable-2026-10-13-598-g42d87"),
                "stable-2026-10-13-598-g42d87",
            ),
            (Nightly, None, "nightly 10-04 14:02"),
            (Dev, Some("26.5.1"), "dev"),
            (
                Nightly,
                Some("pr-326-9dd0b183177a64ec71a2672d1cd7cf0c70bb4877"),
                "pr 326 9dd0b18",
            ),
        ] {
            let words = build(channel, version).words(|_| 0);
            assert_eq!(words, expected);
        }
        let undated = BuildDescriptor {
            built_at_ms: None,
            ..build(Nightly, None)
        };
        assert_eq!(undated.words(|_| 0), "nightly");
    }

    #[test]
    fn the_time_of_a_build_is_the_one_where_the_person_is() {
        let nightly = build(BuildChannel::Nightly, None);
        assert_eq!(nightly.words(|_| 2 * HOUR_MS), "nightly 10-04 16:02");
        assert_eq!(nightly.words(|_| -15 * HOUR_MS), "nightly 10-03 23:02");
    }

    #[test]
    fn a_core_tells_what_it_knows_of_its_build() {
        let nightly = CoreVersions {
            version: "nightly-latest".into(),
            built_at: "2026-10-04T14:02:09Z".into(),
            channel: "nightly-latest".into(),
            ..CoreVersions::default()
        };
        let without_time = CoreVersions {
            built_at: "soon".into(),
            ..nightly.clone()
        };
        for (core, version, built_at_ms) in [
            (&nightly, "nightly-latest", Some(BUILT_MS)),
            (&without_time, "nightly-latest", None),
        ] {
            let expected = BuildDescriptor {
                built_at_ms,
                ..build(BuildChannel::Nightly, Some(version))
            };
            assert_eq!(BuildDescriptor::from(core), expected);
        }
        let silent = BuildDescriptor {
            channel: BuildChannel::Dev,
            version: None,
            built_at_ms: None,
        };
        assert_eq!(BuildDescriptor::from(&CoreVersions::default()), silent);
    }
}
