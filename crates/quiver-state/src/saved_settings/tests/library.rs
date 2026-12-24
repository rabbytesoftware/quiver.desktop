use std::collections::BTreeSet;

use super::*;

pub(super) const BETA: &str = "game@beta";
const OTHER: &str = "other@stable";

pub(super) fn library(arrows: &[&str]) -> BTreeSet<String> {
    arrows.iter().map(ToString::to_string).collect()
}

impl Rig {
    pub(super) fn fill(
        &self,
        arrow: &str,
        password: &str,
    ) {
        self.saved.save(HOST, arrow, &port(), "1").unwrap();
        self.saved.save(HOST, arrow, &token(), password).unwrap();
    }

    pub(super) fn read(
        &self,
        arrows: &[&str],
        jobs: &[DownloadJob],
    ) {
        self.saved
            .keep_library(HOST, &library(arrows), jobs)
            .unwrap();
        self.saved.settle(HOST);
    }

    pub(super) fn held(
        &self,
        arrow: &str,
    ) -> BTreeMap<String, String> {
        self.for_run(arrow, &[port(), token()]).unwrap()
    }

    pub(super) fn known(&self) -> BTreeSet<String> {
        self.saved.read_host(HOST).unwrap().library
    }

    pub(super) fn held_versions(&self) -> BTreeSet<String> {
        self.saved.read_host(HOST).unwrap().held
    }
}

pub(super) fn filled(password: &str) -> BTreeMap<String, String> {
    values(&[("PORT", "1"), ("TOKEN", password)])
}

#[test]
fn a_switch_without_a_job_takes_the_values_along() {
    let rig = rig();
    rig.read(&[GAME, OTHER], &[]);
    rig.fill(GAME, "one");
    rig.read(&[NIGHTLY, OTHER], &[]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.held(GAME), values(&[]));
    assert_eq!(rig.known(), library(&[NIGHTLY, OTHER]));
    let moved = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
    assert_eq!(rig.secrets.all(), moved);
}

#[test]
fn two_switches_in_a_row_take_the_values_to_the_last_one() {
    let done = |from: &str, to: &str| DownloadJob {
        namespace: from.into(),
        switch_to: Some(to.into()),
        stage: DownloadStage::Done,
        ..DownloadJob::default()
    };
    for jobs in [vec![], vec![done(GAME, NIGHTLY), done(NIGHTLY, BETA)]] {
        let rig = rig();
        rig.read(&[GAME], &[]);
        rig.fill(GAME, "one");
        rig.read(&[BETA], &jobs);
        assert_eq!(rig.held(BETA), filled("one"));
    }
}

#[test]
fn a_removed_version_keeps_its_values_while_another_is_there() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
    assert_eq!(rig.known(), library(&[NIGHTLY]));
    assert_eq!(rig.held_versions(), library(&[GAME]));
    rig.read(&[GAME, NIGHTLY], &[]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.known(), library(&[GAME, NIGHTLY]));
    assert_eq!(rig.held_versions(), library(&[]));
}

#[test]
fn a_held_version_does_not_hold_up_the_switch_of_another() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY], &[]);
    rig.read(&[BETA], &[]);
    assert_eq!(rig.held(BETA), filled("two"));
    assert_eq!(rig.held(NIGHTLY), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held_versions(), library(&[GAME]));
}

#[test]
fn a_version_added_later_does_not_take_over_what_is_held() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY], &[]);
    rig.read(&[NIGHTLY, BETA], &[]);
    assert_eq!(rig.held(BETA), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held_versions(), library(&[GAME]));
}

#[test]
fn a_held_version_goes_with_the_last_one_even_when_that_was_removed_live() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY, OTHER], &[]);
    rig.fill(GAME, "one");
    rig.read(&[NIGHTLY, OTHER], &[]);
    rig.saved.forget(HOST, NIGHTLY).unwrap();
    rig.read(&[OTHER], &[]);
    assert_eq!(rig.held(GAME), values(&[]));
    assert_eq!(rig.held_versions(), library(&[]));
    assert_eq!(rig.secrets.all(), BTreeMap::new());
}

#[test]
fn a_held_version_that_is_forgotten_or_moved_is_no_longer_held() {
    let forget = |rig: &Rig| rig.saved.forget(HOST, GAME);
    let carry = |rig: &Rig| rig.saved.move_to(HOST, GAME, BETA);
    for change in [&forget as &dyn Fn(&Rig) -> crate::Result<()>, &carry] {
        let rig = rig();
        rig.read(&[GAME, NIGHTLY], &[]);
        rig.fill(GAME, "one");
        rig.read(&[NIGHTLY], &[]);
        assert_eq!(rig.held_versions(), library(&[GAME]));
        change(&rig).unwrap();
        assert_eq!(rig.held_versions(), library(&[]));
    }
}

#[test]
fn a_version_missing_beside_a_switch_on_its_way_is_held() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    let job = DownloadJob {
        namespace: GAME.into(),
        switch_to: Some(BETA.into()),
        ..DownloadJob::default()
    };
    rig.read(&[BETA], &[job]);
    assert_eq!(rig.held(BETA), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
    assert_eq!(rig.known(), library(&[GAME, BETA]));
    assert_eq!(rig.held_versions(), library(&[NIGHTLY]));
}

#[test]
fn a_file_from_before_these_sets_reads_and_loses_nothing() {
    let kept =
        json!({GAME: {"values": {"PORT": "1"}, "keychain": {}, "allowed": {}, "switched": false}});
    for before in [
        json!({"arrows": kept, "to_delete": []}),
        json!({"arrows": kept, "to_delete": [], "library": [GAME]}),
    ] {
        let rig = rig();
        rig.file.write(HOST, before).unwrap();
        assert_eq!(rig.held(GAME), values(&[("PORT", "1")]));
        rig.read(&[GAME], &[]);
        rig.read(&[NIGHTLY], &[]);
        assert_eq!(rig.held(NIGHTLY), values(&[("PORT", "1")]));
    }
}

#[test]
fn values_never_replace_what_the_new_version_has() {
    let rig = rig();
    rig.read(&[GAME], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
}

#[test]
fn nothing_moves_when_it_is_not_clear_where_to() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[BETA], &[]);
    assert_eq!(rig.held(BETA), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
}

#[test]
fn a_version_that_had_nothing_does_not_hold_up_a_later_switch() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.known(), library(&[NIGHTLY]));
    rig.read(&[BETA], &[]);
    assert_eq!(rig.held(BETA), filled("two"));
}

#[test]
fn when_no_version_is_left_everything_is_forgotten() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY, OTHER], &[]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.fill(OTHER, "three");
    rig.read(&[NIGHTLY, OTHER], &[]);
    rig.read(&[OTHER], &[]);
    assert_eq!(rig.held(GAME), values(&[]));
    assert_eq!(rig.held(NIGHTLY), values(&[]));
    assert_eq!(rig.held(OTHER), filled("three"));
    let left = BTreeMap::from([(secret(OTHER, "TOKEN"), "three".to_string())]);
    assert_eq!(rig.secrets.all(), left);
    assert_eq!(rig.known(), library(&[OTHER]));
}

#[test]
fn a_switch_on_its_way_holds_everything_back() {
    let rig = rig();
    rig.read(&[GAME], &[]);
    rig.fill(GAME, "one");
    let job = DownloadJob {
        namespace: GAME.into(),
        switch_to: Some(NIGHTLY.into()),
        ..DownloadJob::default()
    };
    rig.read(&[], &[job]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.known(), library(&[GAME]));
}
