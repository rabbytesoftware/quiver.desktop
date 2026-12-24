use serde_json::json;

use super::*;
use crate::saved_settings::tests::rig::*;
use crate::saved_settings::{SavedArrow, Secrets, SettingsFile};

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

impl Rig {
    fn fill_old_key(
        &self,
        arrow: &str,
    ) {
        self.save_on(HOST, arrow, &old_key(), "old").unwrap();
    }

    fn recorded(&self) -> BTreeSet<String> {
        self.saved.read_host(HOST).unwrap().finished_switches
    }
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
    assert_eq!(rig.kept_secrets(), moved);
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
    assert_eq!(rig.kept_secrets(), BTreeMap::new());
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
    assert_eq!(rig.kept_secrets(), left);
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
    assert_eq!(rig.kept_secrets(), BTreeMap::from(both));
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
    assert_eq!(rig.kept_secrets(), left);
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
    assert_eq!(rig.kept_secrets(), left);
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
    assert_eq!(rig.kept_secrets(), BTreeMap::from(both));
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
    assert_eq!(rig.kept_secrets(), left);
}

#[test]
fn values_move_to_a_version_that_has_only_a_mark() {
    let rig = rig();
    rig.read(&[GAME], &[]);
    rig.fill(GAME, "one");
    rig.mark(NIGHTLY, &["TOKEN"]);
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(rig.held_versions(), library(&[]));
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.kept_secrets(), left);
}

#[test]
fn a_finished_switch_from_a_version_with_only_a_mark_leaves_the_other_as_it_was() {
    for there_before in [&[GAME] as &[&str], &[GAME, NIGHTLY]] {
        let rig = rig();
        rig.read(there_before, &[]);
        let before = rig.fill_and_allow(NIGHTLY, "two");
        rig.mark(GAME, &["TOKEN", "OLD_KEY"]);
        rig.read(&[NIGHTLY], &[finished("1", GAME, NIGHTLY)]);
        let with_the_news = SavedArrow {
            not_saved: ["OLD_KEY".into()].into(),
            ..before
        };
        assert_eq!(rig.saved.of(HOST, NIGHTLY), with_the_news);
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        let left = BTreeMap::from([token_of(NIGHTLY, "two")]);
        assert_eq!(rig.kept_secrets(), left);
    }
}

#[test]
fn a_missing_version_with_only_a_mark_is_not_held() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.mark(GAME, &["TOKEN"]);
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.held_versions(), library(&[]));
}
