use std::collections::BTreeSet;

use super::library::{filled, library, BETA};
use super::*;

const OLD_KEY: &str = "OLD_KEY";

fn finished(
    id: &str,
    from: &str,
    to: &str,
) -> DownloadJob {
    DownloadJob {
        id: id.into(),
        namespace: from.into(),
        switch_to: Some(to.into()),
        stage: DownloadStage::Done,
        ..DownloadJob::default()
    }
}

fn old_key() -> ArrowVariable {
    variable(OLD_KEY, VariableType::String, Some(true))
}

impl Rig {
    fn fill_old_key(
        &self,
        arrow: &str,
    ) {
        self.saved.save(HOST, arrow, &old_key(), "old").unwrap();
    }

    fn recorded(&self) -> BTreeSet<String> {
        self.saved.read_host(HOST).unwrap().finished_switches
    }
}

fn token_of(
    arrow: &str,
    password: &str,
) -> (SecretName, String) {
    (secret(arrow, "TOKEN"), password.to_string())
}

#[test]
fn an_old_job_never_replaces_what_the_target_got_since() {
    let rig = rig();
    let job = [finished("j", GAME, NIGHTLY)];
    rig.read(&[GAME], &[]);
    rig.fill(GAME, "one");
    rig.read(&[NIGHTLY], &job);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    rig.fill(NIGHTLY, "two");
    rig.read(&[GAME, NIGHTLY], &job);
    rig.fill(GAME, "three");
    rig.read(&[NIGHTLY], &job);
    assert_eq!(rig.held(NIGHTLY), filled("two"));
    assert_eq!(rig.held(GAME), filled("three"));
    assert_eq!(rig.held_versions(), library(&[GAME]));
    let both = [token_of(NIGHTLY, "two"), token_of(GAME, "three")];
    assert_eq!(rig.secrets.all(), BTreeMap::from(both));
}

#[test]
fn a_real_switch_to_a_held_version_replaces_everything_it_had() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.fill_old_key(NIGHTLY);
    rig.saved
        .allow(HOST, NIGHTLY, "_execute", &port_permission())
        .unwrap();
    rig.read(&[GAME], &[]);
    assert_eq!(rig.held_versions(), library(&[NIGHTLY]));
    rig.read(&[NIGHTLY], &[finished("j", GAME, NIGHTLY)]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert!(!rig.saved.has_allowed(HOST, NIGHTLY));
    assert_eq!(rig.held_versions(), library(&[]));
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.secrets.all(), left);
}

#[test]
fn a_version_removed_and_switched_to_in_one_absence_has_the_new_values() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.fill_old_key(NIGHTLY);
    rig.read(&[NIGHTLY], &[finished("j", GAME, NIGHTLY)]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.secrets.all(), left);
}

#[test]
fn a_version_that_was_never_in_the_library_replaces_nothing() {
    let rig = rig();
    rig.read(&[NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY], &[finished("j", GAME, NIGHTLY)]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
    let both = [token_of(GAME, "one"), token_of(NIGHTLY, "two")];
    assert_eq!(rig.secrets.all(), BTreeMap::from(both));
}

#[test]
fn the_recorded_jobs_are_the_finished_switches_still_in_the_queue() {
    let rig = rig();
    let install = DownloadJob {
        id: "install".into(),
        switch_to: None,
        ..finished("", GAME, NIGHTLY)
    };
    let waiting = DownloadJob {
        id: "waiting".into(),
        stage: DownloadStage::Queued,
        ..finished("", GAME, BETA)
    };
    let done = finished("j", GAME, NIGHTLY);
    rig.read(&[NIGHTLY], &[install, waiting, done]);
    assert_eq!(rig.recorded(), library(&["j"]));
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.recorded(), library(&[]));
}

#[test]
fn a_file_without_the_recorded_jobs_still_follows_a_switch() {
    let rig = rig();
    let kept = json!({"values": {"PORT": "1"}, "keychain": {"TOKEN": GAME}, "allowed": {}, "switched": false});
    let before = json!({"arrows": {GAME: kept}, "to_delete": [], "library": [GAME], "held": []});
    rig.file.write(HOST, before).unwrap();
    rig.secrets.set(&secret(GAME, "TOKEN"), "one").unwrap();
    rig.read(&[NIGHTLY], &[finished("j", GAME, NIGHTLY)]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.secrets.all(), left);
}
