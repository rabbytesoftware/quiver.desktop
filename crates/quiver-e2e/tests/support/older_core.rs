use std::process::Command;

use super::env::required;
use super::home::Home;

pub fn write_as_an_older_core(
    home: &Home,
    own: u32,
    number: u32,
) {
    let store = home.quiver().join("state").join("events");
    let done = Command::new("python3")
        .arg(required("QUIVER_E2E_OLDER_RECORDS"))
        .arg(store)
        .args([own.to_string(), number.to_string()])
        .output()
        .expect("run python3");
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{said}");
}
