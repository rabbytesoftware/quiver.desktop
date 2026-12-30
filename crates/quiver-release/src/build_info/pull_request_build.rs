use std::fmt::{self, Display, Formatter};

use super::release_number::is_count;
use super::stamp::valid_commit;

const PREFIX: &str = "pr-";
const SHOWN_DIGITS: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestBuild {
    number: String,
    commit: String,
}

impl PullRequestBuild {
    pub fn read(label: &str) -> Option<Self> {
        let (number, commit) = label.trim().strip_prefix(PREFIX)?.split_once('-')?;
        let commit = valid_commit(commit)?;
        is_count(number).then(|| Self {
            number: number.to_owned(),
            commit: commit.to_owned(),
        })
    }
}

impl Display for PullRequestBuild {
    fn fmt(
        &self,
        out: &mut Formatter<'_>,
    ) -> fmt::Result {
        write!(out, "pr {} {}", self.number, &self.commit[..SHOWN_DIGITS])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "9dd0b183177a64ec71a2672d1cd7cf0c70bb4877";

    #[test]
    fn a_build_of_a_pull_request_names_its_number_and_its_commit() {
        for (label, expected) in [
            (format!("pr-326-{SHA}"), Some("pr 326 9dd0b18")),
            (format!("pr-x-{SHA}"), None),
            (format!("pr--{SHA}"), None),
            (format!("pr-{SHA}"), None),
            (format!("beta-326-{SHA}"), None),
            ("pr-326-9dd0b18".to_owned(), None),
            ("pr-326".to_owned(), None),
            ("nightly-latest".to_owned(), None),
        ] {
            let read = PullRequestBuild::read(&label).map(|build| build.to_string());
            assert_eq!(read.as_deref(), expected, "{label}");
        }
    }
}
