use crate::domain::AvailableVersion;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Release {
    pub name: String,
    pub commit: Option<String>,
}

impl Release {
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
        if self.commit.is_some() && other.commit.is_some() {
            return self.commit == other.commit;
        }
        let number = number_of(&self.name);
        begins_with_a_number(number) && number == number_of(&other.name)
    }
}

impl From<AvailableVersion> for Release {
    fn from(found: AvailableVersion) -> Self {
        Self::at(&found.reference, &found.commit)
    }
}

fn number_of(release: &str) -> &str {
    let release = release.trim();
    let release = release.rsplit_once('@').map_or(release, |(_, name)| name);
    release.trim_start_matches(|letter: char| !letter.is_ascii_digit())
}

fn begins_with_a_number(release: &str) -> bool {
    let first = release.split(['.', '-', '+']).next().unwrap_or_default();
    first.parse::<u64>().is_ok()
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
    fn two_known_commits_decide_whatever_the_names_say() {
        for (one, other, is_same) in [
            (("nightly-latest", "a1"), ("nightly-latest", "a1"), true),
            (("nightly-latest", "a1"), ("nightly-latest", "b2"), false),
            (("v2", "a1"), ("v2", "b2"), false),
            (("v2", "a1"), ("stable", "a1"), true),
            (("v2", "a1"), ("v2", ""), true),
            (("nightly-latest", "a1"), ("nightly-latest", ""), false),
        ] {
            let [one, other] = [one, other].map(|(name, commit)| Release::at(name, commit));
            assert_eq!(one.is_same_as(&other), is_same, "{one:?} {other:?}");
        }
    }
}
