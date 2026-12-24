#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use quiver_app::logging::{install, Threshold};

const LINE_BEFORE_THE_PANIC: u32 = line!();

fn fail() {
    panic!("no answer for token=abc\nfrom the host");
}

fn told(folder: &Path) -> Vec<String> {
    fs::read_to_string(folder.join("quiver.log"))
        .unwrap()
        .lines()
        .map(|line| line.split_once(' ').unwrap().1.to_owned())
        .collect()
}

#[test]
fn what_quiver_says_and_a_panic_are_in_the_file() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("quiver");
    install(&folder, Threshold::named(None)).unwrap();

    log::info!(target: "quiver_state", "reached https://me:pw@host/x?token=abc");
    log::debug!(target: "quiver_state", "a detail");
    log::info!(target: "hyper", "a connection");
    log::warn!(target: "hyper", "a broken connection");
    let ended = std::thread::Builder::new()
        .name("worker".to_owned())
        .spawn(fail);
    assert!(ended.unwrap().join().is_err());

    let panicked = format!(
        "ERROR quiver_app::logging::panics: thread worker: panicked at {}:{}:5:\\n\
         no answer for token=[hidden]\\nfrom the host",
        file!(),
        LINE_BEFORE_THE_PANIC + 3
    );
    let before = [
        "INFO quiver_state: reached https://[hidden]@host/x?[hidden]",
        "WARN hyper: a broken connection",
    ];
    assert_eq!(told(&folder), [&before[..], &[&panicked]].concat());

    log::error!(target: "quiver_app", "after the panic");
    log::logger().flush();
    assert_eq!(
        told(&folder).last().unwrap(),
        "ERROR quiver_app: after the panic"
    );
}
