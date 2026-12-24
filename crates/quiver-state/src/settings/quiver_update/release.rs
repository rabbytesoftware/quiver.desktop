use crate::domain::AvailableVersion;

type Order = (Vec<u64>, bool, Vec<u64>);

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
        let has_same_commit = self.commit.is_some() && self.commit == other.commit;
        let has_same_number = number_of(&self.name) == number_of(&other.name);
        has_same_commit || (has_same_number && self.order().is_some())
    }

    pub fn is_newer_than(
        &self,
        other: &Self,
    ) -> bool {
        let (order, before) = (self.order(), other.order());
        order.is_some() && before.is_some() && order > before
    }

    fn order(&self) -> Option<Order> {
        let number = number_of(&self.name);
        let without_build = number.split_once('+').map_or(number, |(number, _)| number);
        let mut rest = without_build.split(['.', '-']).peekable();
        let mut numbers = Vec::new();
        while let Some(number) = rest.peek().and_then(|part| part.parse().ok()) {
            numbers.push(number);
            rest.next();
        }
        let is_final = rest.peek().is_none();
        let of_the_rest = rest.flat_map(|part| part.split(|letter: char| !letter.is_ascii_digit()));
        let of_the_rest = of_the_rest.filter_map(|digits| digits.parse().ok());
        (!numbers.is_empty()).then(|| (numbers, is_final, of_the_rest.collect()))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_decides_only_when_it_has_a_number() {
        for (one, other, is_same) in [
            ("stable-26.5", "v26.5", true),
            ("github.com/a/b@stable-26.5", "stable-26.5", true),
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
    fn a_tag_that_moves_is_told_by_its_commit() {
        let nightly = |commit| Release::at("nightly-latest", commit);
        for (other, is_same) in [
            (nightly("a1"), true),
            (nightly("b2"), false),
            (nightly(""), false),
            (Release::at("main", "a1"), true),
        ] {
            assert_eq!(nightly("a1").is_same_as(&other), is_same, "{other:?}");
        }
    }

    #[test]
    fn the_order_is_that_of_the_numbers_and_leaves_out_the_build() {
        for (newer, older) in [
            ("v10", "v9"),
            ("v2.0.1", "v2"),
            ("v2.0.1+3", "v2.0.0"),
            ("v2.0.0", "v2.0.0-rc1"),
            ("v2.0.0-rc10", "v2.0.0-rc9"),
            ("v3", "v2.0.0-rc1"),
            ("nightly-2026-12-24", "nightly-2026-12-23"),
        ] {
            let [newer, older] = [newer, older].map(Release::named);
            assert!(newer.is_newer_than(&older), "{newer:?} {older:?}");
            assert!(!older.is_newer_than(&newer), "{older:?} {newer:?}");
        }
        for (one, other) in [
            ("v2.0.1+3", "v2.0.1"),
            ("nightly-latest", "v1"),
            ("main", "stable"),
        ] {
            let [one, other] = [one, other].map(Release::named);
            assert!(!one.is_newer_than(&other) && !other.is_newer_than(&one));
        }
    }
}
