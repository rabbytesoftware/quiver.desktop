use std::collections::BTreeSet;

use crate::namespace::bare_namespace;

pub fn versions_of(
    arrows: &BTreeSet<String>,
    bare: &str,
) -> BTreeSet<String> {
    arrows
        .iter()
        .filter(|arrow| bare_namespace(arrow) == bare)
        .cloned()
        .collect()
}

pub fn bare_names(arrows: &BTreeSet<String>) -> BTreeSet<String> {
    arrows
        .iter()
        .map(|arrow| bare_namespace(arrow).to_string())
        .collect()
}

fn the_only(arrows: &BTreeSet<String>) -> Option<&String> {
    arrows.first().filter(|_| arrows.len() == 1)
}

pub fn only_switch<'a>(
    missing: &'a BTreeSet<String>,
    new: &'a BTreeSet<String>,
) -> Option<(&'a str, &'a str)> {
    Some((the_only(missing)?, the_only(new)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arrows(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn versions_belong_to_the_name_before_the_selector() {
        let library = arrows(&["a@v1", "a@v2", "ab@v1", "b"]);
        assert_eq!(versions_of(&library, "a"), arrows(&["a@v1", "a@v2"]));
        assert_eq!(bare_names(&library), arrows(&["a", "ab", "b"]));
    }

    #[test]
    fn one_missing_version_and_one_new_one_are_a_switch() {
        let (none, one, two) = (arrows(&[]), arrows(&["a@v1"]), arrows(&["a@v2", "a@v3"]));
        let new = arrows(&["a@v9"]);
        for (missing, new, expected) in [
            (&one, &new, Some(("a@v1", "a@v9"))),
            (&none, &new, None),
            (&one, &none, None),
            (&two, &new, None),
            (&one, &two, None),
        ] {
            assert_eq!(only_switch(missing, new), expected, "{missing:?} {new:?}");
        }
    }
}
