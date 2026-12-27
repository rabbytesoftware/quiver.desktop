use std::fmt::{self, Display, Formatter};

use quiver_release::build_info::{is_count, is_release_number};

use super::BuildChannel;

const PREFIXES: [(&str, BuildChannel); 3] = [
    ("stable-", BuildChannel::Stable),
    ("beta-", BuildChannel::Beta),
    ("hotfix-", BuildChannel::Hotfix),
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct ReleaseVersion {
    series: String,
    build: Option<u32>,
}

impl ReleaseVersion {
    pub(super) fn read(label: &str) -> Option<Self> {
        let (_, bare) = split_label(label);
        if is_release_number(bare) {
            return Some(Self {
                series: bare.to_owned(),
                build: None,
            });
        }
        let (series, count) = bare.rsplit_once('-')?;
        (is_release_number(series) && is_count(count)).then(|| Self {
            series: series.to_owned(),
            build: count.parse().ok(),
        })
    }
}

impl Display for ReleaseVersion {
    fn fmt(
        &self,
        out: &mut Formatter<'_>,
    ) -> fmt::Result {
        match self.build {
            Some(build) => write!(out, "{} #{build}", self.series),
            None => out.write_str(&self.series),
        }
    }
}

pub(super) fn split_label(label: &str) -> (Option<BuildChannel>, &str) {
    let label = label.trim();
    PREFIXES
        .into_iter()
        .find_map(|(prefix, channel)| Some((Some(channel), label.strip_prefix(prefix)?)))
        .unwrap_or((None, label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_reads_with_or_without_its_channel_and_its_build_count() {
        for (label, expected) in [
            ("26.5.1", Some("26.5.1")),
            ("beta-26.5-4", Some("26.5 #4")),
            ("2026-09-27", Some("2026-09-27")),
            ("hotfix-2026-09-27-2", Some("2026-09-27 #2")),
            ("stable-2026-10-13.1", Some("2026-10-13.1")),
            ("hotfix-2026-09-27.1-1", Some("2026-09-27.1 #1")),
            ("stable-2026-13-01", None),
            ("stable-2026-10-13-598-g42d87f0", None),
            ("", None),
            ("latest", None),
            ("26", None),
            ("1.2.x", None),
            ("v1.2", None),
        ] {
            let read = ReleaseVersion::read(label).map(|version| version.to_string());
            assert_eq!(read.as_deref(), expected, "{label}");
        }
    }

    fn stable_and_beta_of(answer: &str) -> Vec<String> {
        let answer: serde_json::Value = serde_json::from_str(answer).unwrap();
        let channels = answer["data"]["channels"].as_array().unwrap().iter();
        let ordered = channels.filter(|channel| channel["kind"] == "ordered");
        let members = ordered.flat_map(|channel| channel["members"].as_array().unwrap());
        members
            .map(|name| name.as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn the_real_releases_of_quiver_all_read() {
        const CORE: &str = include_str!("../../../tests/fixtures/real/quiver.core.channels.json");
        const DESKTOP: &str =
            include_str!("../../../tests/fixtures/real/quiver.desktop.channels.json");
        let read = |answer| -> Vec<Option<String>> {
            let names = stable_and_beta_of(answer);
            let versions = names.iter().map(|name| ReleaseVersion::read(name));
            versions.map(|version| Some(version?.to_string())).collect()
        };
        let known = |names: &[&str]| -> Vec<Option<String>> {
            names.iter().map(|name| Some((*name).to_owned())).collect()
        };
        assert_eq!(read(DESKTOP), known(&["2026-10-13", "2026-10-13"]));
        assert_eq!(
            read(CORE),
            known(&[
                "2026-10-13",
                "26.5.1",
                "26.5",
                "2026-10-13",
                "2026-09-27",
                "26.5 #4",
                "26.5 #3",
                "26.5 #2",
                "26.5 #1",
                "26.5"
            ])
        );
    }

    #[test]
    fn only_the_channel_of_a_release_comes_off_its_label() {
        for (label, expected) in [
            ("beta-26.5-4", (Some(BuildChannel::Beta), "26.5-4")),
            ("stable-26.5.1", (Some(BuildChannel::Stable), "26.5.1")),
            ("26.5.1", (None, "26.5.1")),
            ("nightly-latest", (None, "nightly-latest")),
        ] {
            assert_eq!(split_label(label), expected, "{label}");
        }
    }
}
