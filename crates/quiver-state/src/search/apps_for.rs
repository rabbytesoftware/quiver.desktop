mod app_for;
mod apps_for_input;
mod for_group;

use std::cmp::Reverse;
use std::collections::BTreeMap;

use super::path::AppInField;
use crate::domain::AcceptedType;
use crate::extensions::has_installed_version;
use crate::namespace::{bare_namespace, name_in};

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
            Reverse(has_installed_version(input.library, &found.app.namespace)),
            found.app.name.to_lowercase(),
        )
    });
    apps.truncate(APPS_SHOWN);
    ForGroup { apps, total }
}

fn apps_found<'a>(input: &AppsForInput<'a>) -> BTreeMap<&'a str, usize> {
    let mut found = BTreeMap::new();
    for entry in input.answer {
        if !entry.accepts.is_empty() {
            found.entry(bare_namespace(&entry.namespace)).or_insert(0);
        }
        if let Some(extends) = &entry.extends {
            *found.entry(bare_namespace(&extends.namespace)).or_insert(0) += 1;
        }
    }
    found.retain(|namespace, _| !input.left_out.contains(namespace));
    found
}

fn describe(
    input: &AppsForInput<'_>,
    namespace: &str,
) -> AppInField {
    let of = |name: &str, icon: &Option<String>, accepts: &[AcceptedType]| AppInField {
        namespace: namespace.to_owned(),
        name: name.to_owned(),
        icon: icon.clone(),
        accepts: accepts.to_vec(),
    };
    let kept = input
        .library
        .iter()
        .find(|entry| bare_namespace(&entry.namespace) == namespace);
    if let Some(entry) = kept {
        return of(&entry.name, &entry.icon, &entry.accepts);
    }
    let found = input
        .answer
        .iter()
        .find(|entry| bare_namespace(&entry.namespace) == namespace);
    match found {
        Some(entry) => of(&entry.name, &entry.icon, &entry.accepts),
        None => of(name_in(namespace), &None, &[]),
    }
}

fn is_named(
    app: &AppInField,
    words: &str,
) -> bool {
    let words = words.trim().to_lowercase();
    !words.is_empty() && app.name.to_lowercase().contains(&words)
}

#[cfg(test)]
mod tests {
    use super::super::path::SearchPath;
    use super::super::relevance::fixtures::entry;
    use super::*;
    use crate::domain::{AcceptedType, ArrowEntry, Extends, SearchEntry};
    use crate::i18n::{Locale, Translator};
    use crate::library::fixtures::entry as kept;

    fn result(name: &str) -> SearchEntry {
        entry(&format!("h/o/{name}"), name)
    }

    fn extending(
        app: &str,
        name: &str,
    ) -> SearchEntry {
        SearchEntry {
            extends: Some(Extends {
                namespace: app.into(),
                extension_type: "tool".into(),
            }),
            ..result(name)
        }
    }

    fn accepting(name: &str) -> SearchEntry {
        SearchEntry {
            accepts: vec![AcceptedType {
                key: "tool".into(),
                label: "Tool".into(),
                plural: "Tools".into(),
            }],
            ..result(name)
        }
    }

    fn sample() -> [SearchEntry; 6] {
        [
            extending("h/o/code", "git-lens"),
            extending("h/o/code", "git-graph"),
            extending("h/o/notes", "git-notes"),
            accepting("git-app"),
            accepting("zed"),
            result("plain"),
        ]
    }

    fn found(
        library: &[ArrowEntry],
        words: &str,
        filter: &str,
    ) -> ForGroup {
        apps_for(&AppsForInput {
            answer: &sample(),
            library,
            left_out: &[],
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
                accepts: vec![],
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
            let library = [kept("h/o/zed", "zed")];
            let mut group = found(&library, words, filter);
            for found in &mut group.apps {
                found.app.accepts.clear();
            }
            let expected = ForGroup {
                apps: expected,
                total: 4,
            };
            assert_eq!(group, expected, "{words}, {filter}");
        }
    }

    #[test]
    fn an_app_brings_its_types_from_the_library_and_else_from_the_answer() {
        let in_the_library = [kept("h/o/zed", "zed")];
        for (library, types) in [(&in_the_library[..], 0), (&[][..], 1)] {
            let group = found(library, "", "zed");
            assert_eq!(group.apps[0].app.accepts.len(), types);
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
