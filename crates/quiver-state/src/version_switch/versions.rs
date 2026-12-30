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

pub fn the_only<'a>(mut arrows: impl Iterator<Item = &'a String>) -> Option<&'a str> {
    let first = arrows.next()?;
    arrows.next().is_none().then_some(first)
}

pub fn guessed_switch<'a>(
    missing: &'a BTreeSet<String>,
    came: &'a BTreeSet<String>,
) -> Option<(&'a str, &'a str)> {
    Some((the_only(missing.iter())?, the_only(came.iter())?))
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
    fn one_missing_version_and_one_that_came_by_itself_are_a_switch() {
        let (none, one, two) = (arrows(&[]), arrows(&["a@v1"]), arrows(&["a@v2", "a@v3"]));
        let came = arrows(&["a@v2"]);
        for (missing, came, expected) in [
            (&one, &came, Some(("a@v1", "a@v2"))),
            (&none, &came, None),
            (&one, &none, None),
            (&two, &one, None),
            (&one, &two, None),
        ] {
            let found = guessed_switch(missing, came);
            assert_eq!(found, expected, "{missing:?} {came:?}");
        }
    }
}
