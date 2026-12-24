use std::collections::BTreeSet;
use std::fmt::Debug;
use std::path::PathBuf;

use serde::de::DeserializeOwned;

pub type Check = (&'static str, fn(&str));

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/contract")
}

pub fn example_names() -> BTreeSet<String> {
    std::fs::read_dir(folder())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "source.txt")
        .collect()
}

pub fn text(name: &str) -> String {
    std::fs::read_to_string(folder().join(name)).expect(name)
}

pub fn assert_reads<T: DeserializeOwned + PartialEq + Debug>(
    example: &str,
    expected: T,
) {
    assert_eq!(serde_json::from_str::<T>(example).unwrap(), expected);
}

pub fn strings<const N: usize>(values: [&str; N]) -> Option<Vec<String>> {
    Some(values.map(String::from).to_vec())
}
