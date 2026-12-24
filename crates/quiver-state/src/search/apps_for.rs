mod app_for;
mod apps_for_input;
mod for_group;

use std::cmp::Reverse;
use std::collections::BTreeMap;

use super::path::AppInField;
use crate::arrow_details::RunState;
use crate::namespace::bare_namespace;

pub use app_for::AppFor;
pub use apps_for_input::AppsForInput;
pub use for_group::ForGroup;

const APPS_SHOWN: usize = 3;

pub fn apps_for(input: &AppsForInput<'_>) -> ForGroup {
    let found = apps_found(input);
    let total = found.len();
    let mut apps: Vec<AppFor> = found
        .into_iter()
        .map(|(namespace, matches)| AppFor {
            app: describe(input, namespace),
            matches,
        })
        .filter(|found| input.filter.trim().is_empty() || is_named(&found.app, input.filter))
        .collect();
    apps.sort_by_cached_key(|found| {
        (
            Reverse(is_named(&found.app, input.words)),
            Reverse(found.matches),
            Reverse(is_installed(input, &found.app.namespace)),
            found.app.name.to_lowercase(),
        )
    });
    apps.truncate(APPS_SHOWN);
    ForGroup { apps, total }
}

fn apps_found<'a>(input: &AppsForInput<'a>) -> BTreeMap<&'a str, usize> {
    let mut found = BTreeMap::new();
    for entry in input.answer {
        let Some(marks) = input.marks.of(&entry.namespace) else {
            continue;
        };
        if !marks.accepts.is_empty() {
            found.entry(bare_namespace(&entry.namespace)).or_insert(0);
        }
        if let Some(extends) = &marks.extends {
            *found.entry(bare_namespace(&extends.namespace)).or_insert(0) += 1;
        }
    }
    found
}

fn describe(
    input: &AppsForInput<'_>,
    namespace: &str,
) -> AppInField {
    let of = |name: &str, icon: &Option<String>| AppInField {
        namespace: namespace.to_owned(),
        name: name.to_owned(),
        icon: icon.clone(),
    };
    let kept = input
        .library
        .iter()
        .map(|arrow| &arrow.entry)
        .find(|entry| bare_namespace(&entry.namespace) == namespace);
    if let Some(entry) = kept {
        return of(&entry.name, &entry.icon);
    }
    let found = input
        .answer
        .iter()
        .find(|entry| bare_namespace(&entry.namespace) == namespace);
    match found {
        Some(entry) => of(&entry.name, &entry.icon),
        None => of(namespace.rsplit('/').next().unwrap_or(namespace), &None),
    }
}

fn is_named(
    app: &AppInField,
    words: &str,
) -> bool {
    let words = words.trim().to_lowercase();
    !words.is_empty() && app.name.to_lowercase().contains(&words)
}

fn is_installed(
    input: &AppsForInput<'_>,
    namespace: &str,
) -> bool {
    input
        .library
        .iter()
        .filter(|arrow| bare_namespace(&arrow.entry.namespace) == namespace)
        .any(|arrow| {
            !matches!(
                RunState::from(arrow.entry.state),
                RunState::Absent | RunState::Removed
            )
        })
}

#[cfg(test)]
mod tests {
    use super::super::path::SearchPath;
    use super::super::relevance::fixtures::entry;
    use super::*;
    use crate::domain::SearchEntry;
    use crate::i18n::{Locale, Translator};
    use crate::library::fixtures::entry as kept;
    use crate::library::LibraryArrow;
    use crate::tile::{AcceptedType, Extends, Marks, MarksBook};

    fn extending(app: &str) -> Marks {
        Marks {
            extends: Some(Extends {
                namespace: app.into(),
                extension_type: "tool".into(),
            }),
            ..Marks::default()
        }
    }

    fn accepting() -> Marks {
        Marks {
            accepts: vec![AcceptedType {
                key: "tool".into(),
                label: "Tool".into(),
                plural: "Tools".into(),
            }],
            ..Marks::default()
        }
    }

    fn sample() -> (Vec<SearchEntry>, MarksBook) {
        let mut marks = MarksBook::default();
        let answer = [
            ("h/o/git-lens", extending("h/o/code")),
            ("h/o/git-graph", extending("h/o/code")),
            ("h/o/git-notes", extending("h/o/notes")),
            ("h/o/git-app", accepting()),
            ("h/o/zed", accepting()),
            ("h/o/plain", Marks::default()),
        ]
        .map(|(namespace, mark)| {
            marks.record(namespace, mark);
            entry(namespace, namespace.rsplit('/').next().unwrap())
        });
        (answer.to_vec(), marks)
    }

    fn found(
        library: &[LibraryArrow],
        words: &str,
        filter: &str,
    ) -> ForGroup {
        let (answer, marks) = sample();
        apps_for(&AppsForInput {
            answer: &answer,
            marks: &marks,
            library,
            words,
            filter,
        })
    }

    fn app(
        name: &str,
        matches: usize,
    ) -> AppFor {
        AppFor {
            app: AppInField {
                namespace: format!("h/o/{name}"),
                name: name.into(),
                icon: None,
            },
            matches,
        }
    }

    #[test]
    fn the_named_app_is_first_then_the_most_matches_then_the_installed() {
        for (words, filter, expected) in [
            (
                "git",
                "",
                vec![app("git-app", 0), app("code", 2), app("notes", 1)],
            ),
            (
                "lens",
                "",
                vec![app("code", 2), app("notes", 1), app("zed", 0)],
            ),
            ("lens", " Z", vec![app("zed", 0)]),
            ("lens", "nothing", vec![]),
        ] {
            let library = [kept("h/o/zed", "zed").into()];
            assert_eq!(
                found(&library, words, filter),
                ForGroup {
                    apps: expected,
                    total: 4
                },
                "{words}, {filter}"
            );
        }
    }

    #[test]
    fn an_app_keeps_the_words_only_when_they_found_something_for_it() {
        for (matches, words) in [(2, "git"), (0, "")] {
            let row = app("code", matches);
            assert_eq!(row.opens("git"), SearchPath::in_app(row.app.clone(), words));
            assert_eq!(row.is_dim(), matches == 0);
        }
    }

    #[test]
    fn the_field_counts_the_apps_past_three() {
        let translator = Translator::new(Locale::En);
        for (total, expected) in [(0, "Search apps"), (3, "Search apps"), (4, "Search 4 apps")] {
            let group = ForGroup {
                apps: vec![],
                total,
            };
            assert_eq!(group.placeholder(&translator), expected);
        }
    }
}
