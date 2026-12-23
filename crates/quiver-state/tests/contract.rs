#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "contract/arrows.rs"]
mod arrows;
#[path = "contract/downloads.rs"]
mod downloads;
#[path = "contract/example.rs"]
mod example;
#[path = "contract/methods.rs"]
mod methods;
#[path = "contract/requests.rs"]
mod requests;
#[path = "contract/runs.rs"]
mod runs;

use std::collections::BTreeSet;

use example::{folder, text};

const READERS: &[&str] = &[
    include_str!("contract/arrows.rs"),
    include_str!("contract/downloads.rs"),
    include_str!("contract/methods.rs"),
    include_str!("contract/requests.rs"),
    include_str!("contract/runs.rs"),
];

#[test]
fn every_example_has_a_reader_and_core_is_named() {
    let examples: BTreeSet<String> = std::fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "source.txt")
        .collect();
    assert!(!examples.is_empty());
    for name in examples {
        let quoted = format!("\"{name}\"");
        assert!(READERS.iter().any(|r| r.contains(&quoted)), "{name}");
    }
    let commit = text("source.txt");
    let is_a_commit =
        commit.trim().len() == 40 && commit.trim().chars().all(|c| c.is_ascii_hexdigit());
    assert!(is_a_commit, "{commit}");
}
