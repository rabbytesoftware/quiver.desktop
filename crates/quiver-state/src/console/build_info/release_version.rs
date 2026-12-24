use std::fmt::{self, Display, Formatter};

use super::BuildChannel;

const PREFIXES: [(&str, BuildChannel); 3] = [
    ("stable-", BuildChannel::Stable),
    ("beta-", BuildChannel::Beta),
    ("hotfix-", BuildChannel::Hotfix),
];
const DATE: [usize; 3] = [4, 2, 2];

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct ReleaseVersion {
    series: String,
    build: Option<u32>,
}

impl ReleaseVersion {
    pub(super) fn read(label: &str) -> Option<Self> {
        let (_, bare) = split_label(label);
        if is_series(bare) {
            return Some(Self {
                series: bare.to_owned(),
                build: None,
            });
        }
        let (series, count) = bare.rsplit_once('-')?;
        (is_series(series) && is_number(count)).then(|| Self {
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

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_series(text: &str) -> bool {
    let is_dotted = text.contains('.') && text.split('.').all(is_number);
    is_dotted || is_date(text)
}

fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let lengths: Vec<usize> = parts.iter().map(|part| part.len()).collect();
    lengths == DATE && parts.into_iter().all(is_number)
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
