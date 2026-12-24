use std::collections::BTreeSet;

use super::super::app_page::{installed_in, library_marks};
use super::super::relevance::relevant_local;
use super::ResultsInput;
use crate::domain::{is_quiver_own_component, SearchEntry};
use crate::library::LibraryArrow;
use crate::namespace::bare_namespace;
use crate::tile::MarksBook;

pub(super) fn whole_answer(
    input: &ResultsInput<'_>,
    extensions: &[&LibraryArrow],
) -> Vec<SearchEntry> {
    let mut kept = installed_in(extensions);
    kept.extend_from_slice(input.local);
    let mut seen = BTreeSet::new();
    relevant_local(&kept, input.query)
        .into_iter()
        .chain(input.streamed.iter().cloned())
        .filter(|entry| input.show_self_components || !is_quiver_own_component(&entry.namespace))
        .filter(|entry| seen.insert(bare_namespace(&entry.namespace).to_owned()))
        .collect()
}

pub(super) fn known_marks(
    input: &ResultsInput<'_>,
    extensions: &[&LibraryArrow],
) -> MarksBook {
    let mut marks = library_marks(extensions);
    marks.merge(input.marks);
    marks
}

#[cfg(test)]
mod tests {
    use super::super::results_input::fixtures::{held, network, settled};
    use super::*;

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
            assert_eq!(whole_answer(&input, &[]), expected);
        }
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
            assert_eq!(whole_answer(&input, &[]), expected);
        }
    }
}
