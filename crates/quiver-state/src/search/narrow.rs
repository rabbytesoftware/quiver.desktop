use std::collections::BTreeMap;

use crate::domain::SearchEntry;
use crate::tile::MarksBook;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum FacetKind {
    Type,
    Tag,
    Host,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Facet {
    pub value: String,
    pub label: String,
    pub count: usize,
    pub is_chosen: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Selection {
    pub extension_type: Option<String>,
    pub tag: Vec<String>,
    pub host: Vec<String>,
}

impl Selection {
    pub fn chosen(
        &self,
        kind: FacetKind,
    ) -> &[String] {
        match kind {
            FacetKind::Type => self.extension_type.as_slice(),
            FacetKind::Tag => &self.tag,
            FacetKind::Host => &self.host,
        }
    }

    pub fn has(
        &self,
        kind: FacetKind,
        value: &str,
    ) -> bool {
        self.chosen(kind).iter().any(|chosen| chosen == value)
    }
}

pub fn is_narrowed(selection: &Selection) -> bool {
    *selection != Selection::default()
}

pub fn host_of(entry: &SearchEntry) -> &str {
    entry.namespace.split('/').next().unwrap_or("")
}

pub(super) fn values_of<'a>(
    entry: &'a SearchEntry,
    kind: FacetKind,
    marks: &'a MarksBook,
) -> Vec<&'a str> {
    match kind {
        FacetKind::Type => marks
            .of(&entry.namespace)
            .and_then(|marks| marks.extends.as_ref())
            .map(|extends| extends.extension_type.as_str())
            .into_iter()
            .collect(),
        FacetKind::Tag => entry.tags.iter().map(String::as_str).collect(),
        FacetKind::Host => vec![host_of(entry)],
    }
}

pub(super) fn count_values<'a>(
    entries: &'a [SearchEntry],
    kind: FacetKind,
    marks: &'a MarksBook,
) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    let values = entries
        .iter()
        .flat_map(|entry| values_of(entry, kind, marks));
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    counts
}

pub fn apply_selection(
    entries: &[SearchEntry],
    selection: &Selection,
    marks: &MarksBook,
) -> Vec<SearchEntry> {
    let answers = |entry: &SearchEntry, kind: FacetKind| {
        let has_chosen = values_of(entry, kind, marks)
            .iter()
            .any(|value| selection.has(kind, value));
        selection.chosen(kind).is_empty() || has_chosen
    };
    entries
        .iter()
        .filter(|entry| {
            [FacetKind::Type, FacetKind::Tag, FacetKind::Host]
                .into_iter()
                .all(|kind| answers(entry, kind))
        })
        .cloned()
        .collect()
}

pub fn toggle(
    selection: &Selection,
    kind: FacetKind,
    value: &str,
) -> Selection {
    let was_chosen = selection.has(kind, value);
    let mut next = selection.clone();
    match kind {
        FacetKind::Type => {
            next.extension_type = Some(value.to_owned()).filter(|_| !was_chosen);
        }
        FacetKind::Tag => next.tag = flipped(&selection.tag, value),
        FacetKind::Host => next.host = flipped(&selection.host, value),
    }
    next
}

fn flipped(
    chosen: &[String],
    value: &str,
) -> Vec<String> {
    let mut next: Vec<String> = chosen.iter().filter(|v| *v != value).cloned().collect();
    if next.len() == chosen.len() {
        next.push(value.to_owned());
    }
    next
}

#[cfg(test)]
mod tests {
    use super::super::relevance::fixtures::entry;
    use super::*;
    use crate::tile::{Extends, Marks};

    fn tagged(
        namespace: &str,
        tags: &[&str],
    ) -> SearchEntry {
        SearchEntry {
            tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
            ..entry(namespace, namespace)
        }
    }

    fn entries() -> Vec<SearchEntry> {
        vec![
            tagged("github.com/a/one", &["server", "java"]),
            tagged("github.com/b/two", &["server", "proxy"]),
            tagged("codeberg.org/d/four", &["proxy"]),
        ]
    }

    fn marks() -> MarksBook {
        let mut marks = MarksBook::default();
        for (namespace, extension_type) in
            [("github.com/a/one", "theme"), ("github.com/b/two", "tool")]
        {
            marks.record(
                namespace,
                Marks {
                    extends: Some(Extends {
                        namespace: "github.com/x/app".into(),
                        extension_type: extension_type.into(),
                    }),
                    ..Marks::default()
                },
            );
        }
        marks
    }

    fn selection(
        extension_type: Option<&str>,
        tags: &[&str],
        hosts: &[&str],
    ) -> Selection {
        let owned = |values: &[&str]| values.iter().map(|value| (*value).to_owned()).collect();
        Selection {
            extension_type: extension_type.map(str::to_owned),
            tag: owned(tags),
            host: owned(hosts),
        }
    }

    #[test]
    fn a_group_widens_and_groups_narrow_each_other() {
        for (chosen, expected) in [
            (selection(None, &[], &[]), vec!["one", "two", "four"]),
            (
                selection(None, &["java", "proxy"], &[]),
                vec!["one", "two", "four"],
            ),
            (selection(None, &["proxy"], &["github.com"]), vec!["two"]),
            (selection(None, &["java"], &["codeberg.org"]), vec![]),
            (selection(Some("theme"), &[], &[]), vec!["one"]),
            (selection(Some("theme"), &["proxy"], &[]), vec![]),
        ] {
            let found = apply_selection(&entries(), &chosen, &marks());
            let names: Vec<&str> = found
                .iter()
                .filter_map(|entry| entry.namespace.rsplit('/').next())
                .collect();
            assert_eq!(names, expected, "{chosen:?}");
        }
    }

    #[test]
    fn choosing_twice_leaves_things_as_they_were() {
        let before = selection(Some("theme"), &["proxy"], &[]);
        for (kind, value, once) in [
            (
                FacetKind::Host,
                "github.com",
                selection(Some("theme"), &["proxy"], &["github.com"]),
            ),
            (
                FacetKind::Tag,
                "java",
                selection(Some("theme"), &["proxy", "java"], &[]),
            ),
        ] {
            let chosen = toggle(&before, kind, value);
            assert_eq!(chosen, once);
            assert_eq!(toggle(&chosen, kind, value), before);
        }
    }

    #[test]
    fn only_one_type_is_chosen_at_a_time() {
        let theme = selection(Some("theme"), &[], &[]);
        assert_eq!(
            toggle(&theme, FacetKind::Type, "tool"),
            selection(Some("tool"), &[], &[])
        );
        assert_eq!(
            toggle(&theme, FacetKind::Type, "theme"),
            Selection::default()
        );
    }
}
