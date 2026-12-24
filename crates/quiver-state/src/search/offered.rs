mod facet_column;

use std::collections::BTreeMap;

use super::narrow::{count_values, Facet, FacetKind, Selection};
use crate::domain::SearchEntry;
use crate::tile::{AcceptedType, MarksBook};

pub use facet_column::FacetColumn;

const HOSTS: usize = 4;
const TAGS: usize = 12;
const RESULTS_A_TAG_MUST_LEAVE_OUT: usize = 2;

pub fn offered_facets(
    answer: &[SearchEntry],
    marks: &MarksBook,
    accepts: &[AcceptedType],
    asked_hosts: &[&str],
    selection: &Selection,
) -> FacetColumn {
    FacetColumn {
        types: types(answer, marks, accepts, selection),
        tags: tags(answer, marks, selection),
        hosts: hosts(answer, marks, asked_hosts, selection),
    }
}

fn types(
    answer: &[SearchEntry],
    marks: &MarksBook,
    accepts: &[AcceptedType],
    selection: &Selection,
) -> Vec<Facet> {
    let counts = count_values(answer, FacetKind::Type, marks);
    accepts
        .iter()
        .map(|accepted| Facet {
            value: accepted.key.clone(),
            label: accepted.plural.clone(),
            count: counts.get(accepted.key.as_str()).copied().unwrap_or(0),
            is_chosen: selection.has(FacetKind::Type, &accepted.key),
        })
        .collect()
}

fn tags(
    answer: &[SearchEntry],
    marks: &MarksBook,
    selection: &Selection,
) -> Vec<Facet> {
    let mut counts = count_values(answer, FacetKind::Tag, marks);
    counts.retain(|tag, count| {
        let tells_apart = *count + RESULTS_A_TAG_MUST_LEAVE_OUT <= answer.len();
        tells_apart || selection.has(FacetKind::Tag, tag)
    });
    most_common(counts, TAGS, FacetKind::Tag, selection)
}

fn hosts(
    answer: &[SearchEntry],
    marks: &MarksBook,
    asked: &[&str],
    selection: &Selection,
) -> Vec<Facet> {
    let mut counts = count_values(answer, FacetKind::Host, marks);
    if counts.is_empty() {
        counts = asked.iter().map(|host| (*host, 0)).collect();
    }
    most_common(counts, HOSTS, FacetKind::Host, selection)
}

fn most_common<'a>(
    mut counts: BTreeMap<&'a str, usize>,
    take: usize,
    kind: FacetKind,
    selection: &'a Selection,
) -> Vec<Facet> {
    for chosen in selection.chosen(kind) {
        counts.entry(chosen).or_insert(0);
    }
    let mut facets: Vec<Facet> = counts
        .into_iter()
        .map(|(value, count)| Facet {
            value: value.to_owned(),
            label: value.to_owned(),
            count,
            is_chosen: selection.has(kind, value),
        })
        .collect();
    facets.sort_by_key(|facet| (std::cmp::Reverse(facet.count), facet.value.to_lowercase()));
    let (mut shown, rest) = split_at_most(facets, take);
    shown.extend(rest.into_iter().filter(|facet| facet.is_chosen));
    shown
}

fn split_at_most(
    mut facets: Vec<Facet>,
    take: usize,
) -> (Vec<Facet>, Vec<Facet>) {
    let rest = facets.split_off(take.min(facets.len()));
    (facets, rest)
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
            tags: tags.iter().map(|tag| (*tag).into()).collect(),
            ..entry(namespace, namespace)
        }
    }

    fn facet(
        value: &str,
        count: usize,
    ) -> Facet {
        Facet {
            value: value.into(),
            label: value.into(),
            count,
            is_chosen: false,
        }
    }

    fn chosen(
        value: &str,
        count: usize,
    ) -> Facet {
        Facet {
            is_chosen: true,
            ..facet(value, count)
        }
    }

    fn offered(
        answer: &[SearchEntry],
        selection: &Selection,
    ) -> FacetColumn {
        offered_facets(
            answer,
            &MarksBook::default(),
            &[],
            &["github.com"],
            selection,
        )
    }

    #[test]
    fn a_tag_on_every_result_or_all_but_one_is_not_offered_unless_chosen() {
        let answer = [
            tagged("github.com/a/one", &["server", "java"]),
            tagged("github.com/b/two", &["server", "Proxy"]),
            tagged("github.com/c/three", &["server"]),
            tagged("codeberg.org/d/four", &["Proxy"]),
        ];
        let hosts = vec![facet("github.com", 3), facet("codeberg.org", 1)];
        for (selected, tags) in [
            (vec![], vec![facet("Proxy", 2), facet("java", 1)]),
            (
                vec!["server".to_owned()],
                vec![chosen("server", 3), facet("Proxy", 2), facet("java", 1)],
            ),
        ] {
            let selection = Selection {
                tag: selected,
                ..Selection::default()
            };
            assert_eq!(
                offered(&answer, &selection),
                FacetColumn {
                    types: vec![],
                    tags,
                    hosts: hosts.clone(),
                }
            );
        }
    }

    #[test]
    fn four_sources_and_twelve_tags_at_most_and_what_is_chosen_stays() {
        let tags: Vec<String> = (10..30).map(|n| format!("t{n}")).collect();
        let tags: Vec<&str> = tags.iter().map(String::as_str).collect();
        let mut answer = vec![tagged("h0.com/a/x", &tags)];
        answer.extend((1..6).map(|n| tagged(&format!("h{n}.com/a/x"), &[])));
        let selection = Selection {
            tag: vec!["t29".into()],
            host: vec!["h5.com".into(), "gone.com".into()],
            ..Selection::default()
        };
        let mut expected_tags: Vec<Facet> = (10..22).map(|n| facet(&format!("t{n}"), 1)).collect();
        expected_tags.push(chosen("t29", 1));
        let mut expected_hosts: Vec<Facet> =
            (0..4).map(|n| facet(&format!("h{n}.com"), 1)).collect();
        expected_hosts.extend([chosen("h5.com", 1), chosen("gone.com", 0)]);
        assert_eq!(
            offered(&answer, &selection),
            FacetColumn {
                types: vec![],
                tags: expected_tags,
                hosts: expected_hosts,
            }
        );
    }

    #[test]
    fn the_sources_asked_show_even_when_nothing_matched() {
        assert_eq!(
            offered(&[], &Selection::default()),
            FacetColumn {
                hosts: vec![facet("github.com", 0)],
                ..FacetColumn::default()
            }
        );
    }

    #[test]
    fn the_types_are_the_apps_own_in_its_own_order() {
        let accepts = [("theme", "Themes"), ("tool", "Tools")].map(|(key, plural)| AcceptedType {
            key: key.into(),
            label: key.into(),
            plural: plural.into(),
        });
        let mut marks = MarksBook::default();
        marks.record(
            "github.com/a/one",
            Marks {
                extends: Some(Extends {
                    namespace: "github.com/x/app".into(),
                    extension_type: "tool".into(),
                }),
                ..Marks::default()
            },
        );
        let selection = Selection {
            extension_type: Some("tool".into()),
            ..Selection::default()
        };
        let answer = [entry("github.com/a/one", "One")];
        let offered = offered_facets(&answer, &marks, &accepts, &[], &selection);
        let labelled = |facet: Facet, label: &str| Facet {
            label: label.into(),
            ..facet
        };
        assert_eq!(
            offered.types,
            [
                labelled(facet("theme", 0), "Themes"),
                labelled(chosen("tool", 1), "Tools")
            ]
        );
    }
}
