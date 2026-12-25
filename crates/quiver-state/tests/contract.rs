#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "contract/answers.rs"]
mod answers;
#[path = "contract/arrow_details.rs"]
mod arrow_details;
#[path = "contract/arrow_event_dto.rs"]
mod arrow_event_dto;
#[path = "contract/arrow_events.rs"]
mod arrow_events;
#[path = "contract/downloads.rs"]
mod downloads;
#[path = "contract/example.rs"]
mod example;
#[path = "contract/extensions.rs"]
mod extensions;
#[path = "contract/library.rs"]
mod library;
#[path = "contract/methods.rs"]
mod methods;
#[path = "contract/requests.rs"]
mod requests;
#[path = "contract/runs.rs"]
mod runs;
#[path = "contract/search.rs"]
mod search;

use std::collections::BTreeSet;

use example::{example_names, text, Check};

const COMMIT_LENGTH: usize = 40;

fn checks() -> Vec<Check> {
    [
        arrow_details::CHECKS,
        arrow_events::CHECKS,
        downloads::CHECKS,
        extensions::CHECKS,
        library::CHECKS,
        methods::CHECKS,
        answers::CHECKS,
        requests::CHECKS,
        runs::CHECKS,
        search::CHECKS,
    ]
    .concat()
}

#[test]
fn every_example_has_a_check() {
    let checked: BTreeSet<String> = checks().iter().map(|(name, _)| (*name).into()).collect();
    assert_eq!(checked, example_names());
}

#[test]
fn every_example_reads_as_expected() {
    for (name, check) in checks() {
        println!("{name}");
        check(&text(name));
    }
}

#[test]
fn the_source_is_a_commit() {
    let source = text("source.txt");
    let commit = source.trim();
    assert_eq!(commit.len(), COMMIT_LENGTH);
    assert!(commit.chars().all(|c| c.is_ascii_hexdigit()));
}
