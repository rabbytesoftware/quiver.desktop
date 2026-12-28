use super::*;
use crate::domain::{DownloadStage, DownloadVerb};
use crate::saved_settings::tests::rig::*;
use crate::saved_settings::SavedArrow;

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
fn a_version_that_was_installed_gets_nothing_of_the_one_that_was_removed() {
    let rig = rig();
    rig.read(&[GAME], &[]);
    rig.fill(GAME, "one");
    let install = DownloadJob {
        verb: DownloadVerb::Install,
        namespace: NIGHTLY.into(),
        switch_to: None,
        ..finished("j", GAME, NIGHTLY)
    };
    rig.read(&[NIGHTLY], &[install]);
    assert_eq!(rig.held(NIGHTLY), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held_versions(), library(&[GAME]));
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
fn a_real_switch_to_a_held_version_replaces_its_values_and_keeps_its_answers() {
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
    assert!(rig.saved.has_allowed(HOST, NIGHTLY));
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
fn finished_switches_are_recorded_while_they_are_in_the_queue() {
    let rig = rig();
    rig.read(&[NIGHTLY], &[finished("j", GAME, NIGHTLY)]);
    assert_eq!(rig.recorded(), library(&["j"]));
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.recorded(), library(&[]));
}

#[test]
fn a_switch_seen_live_counts_at_once() {
    let rig = rig();
    let first = finished("j", GAME, NIGHTLY);
    rig.read(&[GAME], &[]);
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    let live = [first, finished("k", NIGHTLY, BETA)];
    rig.saved.count_switches(HOST, &live).unwrap();
    assert_eq!(rig.recorded(), library(&["j"]));
    rig.saved.count_switches(HOST, &live[1..]).unwrap();
    assert_eq!(rig.recorded(), library(&[]));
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

#[test]
fn values_move_to_a_version_that_has_only_an_answer() {
    let rig = rig();
    rig.read(&[GAME], &[]);
    rig.fill(GAME, "one");
    rig.saved
        .allow(HOST, NIGHTLY, "_execute", &port_permission())
        .unwrap();
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(rig.held_versions(), library(&[]));
}

#[test]
fn a_missing_version_with_only_an_answer_is_not_held_and_its_answer_stays() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY], &[]);
    rig.saved
        .allow(HOST, GAME, "_execute", &port_permission())
        .unwrap();
    rig.read(&[NIGHTLY], &[]);
    assert_eq!(rig.held_versions(), library(&[]));
    assert_eq!(rig.saved.allowed(HOST, GAME, "_execute"), port_permission());
}

#[test]
fn an_arrow_that_is_taken_back_keeps_its_values_and_one_that_is_removed_does_not() {
    type Leaves = fn(&Rig);
    let leaves: [Leaves; 2] = [
        |rig| rig.saved.forget(HOST, GAME).unwrap(),
        |rig| rig.read(&[OTHER], &[]),
    ];
    for leave in leaves {
        for (is_taken_back, wanted) in [(true, filled("one")), (false, values(&[]))] {
            let rig = rig();
            rig.fill(GAME, "one");
            rig.read(&[GAME, OTHER], &[]);
            if is_taken_back {
                rig.saved.keep_when_taken_back(HOST, GAME);
            }
            leave(&rig);
            assert_eq!(rig.held(GAME), wanted);
            rig.read(&[GAME, OTHER], &[]);
            leave(&rig);
            assert_eq!(rig.held(GAME), values(&[]), "it left a second time");
        }
    }
}

#[test]
fn an_arrow_that_could_not_be_taken_back_loses_its_values_when_it_is_removed() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.saved.keep_when_taken_back(HOST, GAME);
    rig.read(&[GAME], &[]);
    rig.saved.was_not_taken_back(HOST, GAME);
    rig.saved.forget(HOST, GAME).unwrap();
    assert_eq!(rig.held(GAME), values(&[]));
}
