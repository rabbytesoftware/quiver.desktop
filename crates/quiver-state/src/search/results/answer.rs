use std::collections::BTreeSet;

use super::super::app_page::installed_in;
use super::super::relevance::relevant_local;
use super::ResultsInput;
use crate::domain::{is_quiver_own_component, ArrowEntry, SearchEntry};
use crate::namespace::bare_namespace;

fn with_what_it_extends(
    entry: SearchEntry,
    streamed: &[SearchEntry],
) -> SearchEntry {
    let bare = bare_namespace(&entry.namespace);
    let is_it = |found: &&SearchEntry| bare_namespace(&found.namespace) == bare;
    let found = streamed.iter().find(is_it);
    let extends = entry.extends.clone();
    SearchEntry {
        extends: extends.or_else(|| found?.extends.clone()),
        ..entry
    }
}

pub(super) fn matched(
    input: &ResultsInput<'_>,
    extensions: &[ArrowEntry],
) -> Vec<SearchEntry> {
    let mut kept = installed_in(extensions);
    kept.extend_from_slice(input.local);
    relevant_local(&kept, input.query)
        .into_iter()
        .map(|entry| with_what_it_extends(entry, input.streamed))
        .chain(input.streamed.iter().cloned())
        .filter(|entry| input.show_self_components || !is_quiver_own_component(&entry.namespace))
        .collect()
}

pub(super) fn whole_answer(
    input: &ResultsInput<'_>,
    matched: &[SearchEntry],
) -> Vec<SearchEntry> {
    let asked = input.asked();
    let mut seen = BTreeSet::new();
    matched
        .iter()
        .filter(|entry| asked.lists(entry))
        .filter(|entry| seen.insert(bare_namespace(&entry.namespace)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::results_input::fixtures::{held, network, settled};
    use super::*;
    use crate::domain::Extends;

    #[test]
    fn the_library_is_narrowed_to_the_words_and_the_network_stays_whole() {
        let one = held("github.com/a/rust-one", "rust one");
        let unrelated = held("github.com/a/unrelated", "unrelated");
        let other = network("github.com/c/other", "other");
        for (local, streamed, expected) in [
            (
                vec![one.clone(), unrelated.clone()],
                vec![other.clone()],
                vec![one.clone(), other],
            ),
            (vec![one.clone()], vec![one.clone()], vec![one]),
            (
                vec![unrelated.clone()],
                vec![unrelated.clone()],
                vec![unrelated],
            ),
        ] {
            let input = ResultsInput {
                local: &local,
                streamed: &streamed,
                ..settled("rust")
            };
            assert_eq!(whole_answer(&input, &matched(&input, &[])), expected);
        }
    }

    #[test]
    fn what_only_the_network_says_of_an_extension_is_kept() {
        let seen = network("github.com/a/rust-map", "rust map");
        let extension = SearchEntry {
            extends: Some(Extends {
                namespace: "github.com/a/game".into(),
                extension_type: "map".into(),
            }),
            ..seen.clone()
        };
        let input = ResultsInput {
            local: &[seen],
            streamed: std::slice::from_ref(&extension),
            ..settled("rust")
        };
        assert_eq!(whole_answer(&input, &matched(&input, &[])), [extension]);
    }

    #[test]
    fn quivers_own_components_hide_when_asked() {
        let core = network("github.com/rabbytesoftware/quiver.core", "rust core");
        let rust = network("github.com/x/rust", "rust");
        let streamed = [core.clone(), rust.clone()];
        for (show_self_components, expected) in
            [(true, vec![core, rust.clone()]), (false, vec![rust])]
        {
            let input = ResultsInput {
                streamed: &streamed,
                show_self_components,
                ..settled("rust")
            };
            assert_eq!(whole_answer(&input, &matched(&input, &[])), expected);
        }
    }
}
