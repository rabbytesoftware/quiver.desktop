use std::path::PathBuf;

use serde::de::DeserializeOwned;

pub fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/contract")
}

pub fn text(name: &str) -> String {
    std::fs::read_to_string(folder().join(name)).expect(name)
}

pub fn read<T: DeserializeOwned>(name: &str) -> T {
    serde_json::from_str(&text(name)).expect(name)
}
