use crate::domain::AvailableVersion;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Release {
    pub name: String,
    pub commit: Option<String>,
}

impl Release {
    #[cfg(any(test, feature = "testing"))]
    pub fn named(name: &str) -> Self {
        Self::at(name, "")
    }

    pub fn at(
        name: &str,
        commit: &str,
    ) -> Self {
        Self {
            name: name.to_owned(),
            commit: (!commit.is_empty()).then(|| commit.to_owned()),
        }
    }

    pub fn is_same_as(
        &self,
        other: &Self,
    ) -> bool {
        let numbers = number_of(&self.name).zip(number_of(&other.name));
        let is_same_number = numbers.map(|(one, other)| one == other);
        if is_same_number == Some(false) {
            return false;
        }
        let commits = self.commit.as_ref().zip(other.commit.as_ref());
        let is_same_commit = commits.map(|(one, other)| one == other);
        is_same_commit.or(is_same_number).unwrap_or(false)
    }
}

impl From<AvailableVersion> for Release {
    fn from(found: AvailableVersion) -> Self {
        Self::at(&found.reference, &found.commit)
    }
}

fn number_of(release: &str) -> Option<&str> {
    let release = release.trim();
    let release = release.rsplit_once('@').map_or(release, |(_, name)| name);
    let number = release.trim_start_matches(|letter: char| !letter.is_ascii_digit());
    let first = number.split(['.', '-', '+']).next()?;
    first.parse::<u64>().is_ok().then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_decides_only_when_it_has_a_number() {
        for (one, other, is_same) in [
            ("stable-26.5", "v26.5", true),
            ("github.com/a/b@stable-26.5", "stable-26.5", true),
            ("nightly-2026-12-24", "nightly-2026-12-24", true),
            ("stable-26.5", "stable-26.6", false),
            ("v2.0.1", "v2.0.1+3", false),
            ("nightly-latest", "nightly-latest", false),
            ("main", "stable", false),
            ("main", "main", false),
            ("4fd1", "9fd1", false),
            ("", "", false),
        ] {
            let same = Release::named(one).is_same_as(&Release::named(other));
            assert_eq!(same, is_same, "{one} {other}");
        }
    }

    #[test]
    fn two_numbers_decide_first_and_then_the_commits() {
        for (one, other, is_same) in [
            (("v2", "a1"), ("v3", "a1"), false),
            (("stable-26.5", "a1"), ("stable-26.6", "a1"), false),
            (("v2", "a1"), ("v2", "b2"), false),
            (("v2", "a1"), ("v2", "a1"), true),
            (("v2", "a1"), ("v2", ""), true),
            (("v2", ""), ("v3", ""), false),
            (("nightly-latest", "a1"), ("nightly-latest", "a1"), true),
            (("nightly-latest", "a1"), ("nightly-latest", "b2"), false),
            (("nightly-latest", "a1"), ("nightly-latest", ""), false),
            (("v2", "a1"), ("stable", "a1"), true),
            (("v2", "a1"), ("stable", "b2"), false),
        ] {
            let [one, other] = [one, other].map(|(name, commit)| Release::at(name, commit));
            assert_eq!(one.is_same_as(&other), is_same, "{one:?} {other:?}");
            assert_eq!(other.is_same_as(&one), is_same, "{other:?} {one:?}");
        }
    }
}
