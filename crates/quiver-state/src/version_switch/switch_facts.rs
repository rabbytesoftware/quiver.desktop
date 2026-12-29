use std::collections::BTreeSet;

use super::{the_only, versions_of, Departure};
use crate::namespace::bare_namespace;

pub struct SwitchFacts<'a> {
    pub noted: Option<&'a str>,
    pub is_asked_here: bool,
    pub there: &'a BTreeSet<String>,
    pub came: &'a BTreeSet<String>,
}

impl SwitchFacts<'_> {
    pub fn departure(
        &self,
        arrow: &str,
        holds: impl Fn(&str) -> bool,
    ) -> Departure {
        let came = &versions_of(self.came, bare_namespace(arrow)) & self.there;
        if self.noted.is_none() && came.is_empty() {
            return Departure::Left;
        }
        let noted = self.noted.filter(|to| self.there.contains(*to));
        noted
            .or_else(|| the_only(came.iter()))
            .filter(|to| self.is_asked_here || !holds(to))
            .map_or(Departure::Unclear, |to| Departure::SwitchedTo(to.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arrows(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(ToString::to_string).collect()
    }

    fn to(arrow: &str) -> Departure {
        Departure::SwitchedTo(arrow.into())
    }

    #[test]
    fn a_noted_switch_leads_to_its_version_as_soon_as_that_is_there() {
        let (none, two) = (arrows(&[]), arrows(&["a@v2", "a@v3"]));
        for (noted, is_asked_here, there, came, expected) in [
            ("a@v2", true, &two, &none, to("a@v2")),
            ("a@v2", false, &two, &none, to("a@v2")),
            ("a@v3", true, &two, &none, to("a@v3")),
            ("a@v3", false, &two, &none, Departure::Unclear),
            ("a@v2", true, &none, &none, Departure::Unclear),
            ("a@other", true, &two, &arrows(&["a@v3"]), to("a@v3")),
            ("a@other", true, &two, &two, Departure::Unclear),
        ] {
            let facts = SwitchFacts {
                noted: Some(noted),
                is_asked_here,
                there,
                came,
            };
            let found = facts.departure("a@v1", |arrow| arrow == "a@v3");
            assert_eq!(found, expected, "{noted} {is_asked_here} {there:?}");
        }
    }

    #[test]
    fn a_switch_nobody_noted_is_known_by_the_one_version_that_came_with_nothing() {
        for (there, came, expected) in [
            (vec!["a@v2", "b@v1"], vec!["b@v1"], Departure::Left),
            (vec!["a@v2"], vec!["a@v2"], to("a@v2")),
            (vec!["a@v2", "a@v4"], vec!["a@v2"], to("a@v2")),
            (
                vec!["a@v2", "a@v4"],
                vec!["a@v2", "a@v4"],
                Departure::Unclear,
            ),
            (vec!["a@v3"], vec!["a@v3"], Departure::Unclear),
            (vec![], vec!["a@v2"], Departure::Left),
        ] {
            let facts = SwitchFacts {
                noted: None,
                is_asked_here: false,
                there: &arrows(&there),
                came: &arrows(&came),
            };
            let found = facts.departure("a@v1", |arrow| arrow == "a@v3");
            assert_eq!(found, expected, "{there:?} {came:?}");
        }
    }
}
