use super::*;
use crate::saved_settings::tests::rig::*;
use crate::saved_settings::SavedArrow;

fn held_at(
    rig: &Rig,
    versions: [&str; 2],
) -> [BTreeMap<String, String>; 2] {
    versions.map(|version| rig.held(version))
}

fn asked(rig: &Rig) {
    rig.saved.begin_switch(HOST, GAME, NIGHTLY).unwrap();
}

fn noted_before_a_restart(rig: &mut Rig) {
    asked(rig);
    *rig = rig.restarted();
}

fn leaves(
    rig: &Rig,
    there: &[&str],
    came: &[&str],
) -> Departure {
    let (there, came) = (library(there), library(came));
    let left = rig.saved.follow_departure(HOST, GAME, &there, &came);
    left.unwrap()
}

fn nightly() -> Departure {
    Departure::SwitchedTo(NIGHTLY.into())
}

#[test]
fn a_switch_seen_live_takes_everything_along_and_is_noted_no_longer() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill_and_allow(GAME, "one");
    asked(&rig);
    assert_eq!(leaves(&rig, &[NIGHTLY], &[NIGHTLY]), nightly());
    let moved = [filled("one"), values(&[])];
    assert_eq!(held_at(&rig, [NIGHTLY, GAME]), moved);
    assert!(rig.saved.has_allowed(HOST, NIGHTLY));
    assert_eq!(rig.kept_secrets(), [token_of(NIGHTLY, "one")].into());
    assert_eq!(rig.saved.switches(HOST), BTreeMap::new());
    assert_eq!(rig.known(), library(&[NIGHTLY]));
}

#[test]
fn a_switch_that_ended_while_the_desktop_restarted_takes_everything_along() {
    let mut rig = rig();
    rig.read(&[GAME, OTHER]);
    rig.fill(GAME, "one");
    noted_before_a_restart(&mut rig);
    rig.read(&[NIGHTLY, BETA, OTHER]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.kept_secrets(), [token_of(NIGHTLY, "one")].into());
    assert_eq!(rig.saved.switches(HOST), BTreeMap::new());
}

#[test]
fn a_switch_that_ends_after_the_desktop_restarted_takes_everything_along() {
    let mut rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    noted_before_a_restart(&mut rig);
    for there in [&[GAME] as &[&str], &[GAME, NIGHTLY]] {
        rig.read(there);
        assert_eq!(held_at(&rig, [GAME, NIGHTLY]), [filled("one"), values(&[])]);
    }
    assert_eq!(leaves(&rig, &[NIGHTLY], &[]), nightly());
    assert_eq!(rig.held(NIGHTLY), filled("one"));
}

#[test]
fn a_switch_core_refused_changes_nothing_and_is_forgotten_with_the_next_read() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    asked(&rig);
    rig.saved.switch_was_refused(HOST, GAME);
    rig.read(&[GAME]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.saved.switches(HOST), BTreeMap::new());
}

#[test]
fn a_switch_refused_after_the_arrow_had_its_new_name_takes_everything_along() {
    type Follow = fn(&Rig);
    let ways: [Follow; 2] = [
        |rig| drop(leaves(rig, &[NIGHTLY], &[NIGHTLY])),
        |rig| rig.read(&[NIGHTLY]),
    ];
    for follow in ways {
        let rig = rig();
        rig.read(&[GAME]);
        rig.fill(GAME, "one");
        asked(&rig);
        rig.saved.switch_was_refused(HOST, GAME);
        follow(&rig);
        assert_eq!(rig.held(NIGHTLY), filled("one"));
    }
}

#[test]
fn a_switch_whose_answer_was_lost_stays_noted_until_the_library_shows_it() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    asked(&rig);
    rig.saved.switch_goes_on(HOST, GAME);
    rig.read(&[GAME]);
    assert_eq!(rig.held(GAME), filled("one"));
    rig.read(&[NIGHTLY, BETA]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
}

#[test]
fn a_version_core_names_otherwise_gets_the_values() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    asked(&rig);
    assert_eq!(leaves(&rig, &[BETA, OTHER], &[]), Departure::Unclear);
    assert_eq!(rig.held(GAME), filled("one"));
    rig.saved.switch_goes_to(HOST, GAME, BETA).unwrap();
    rig.read(&[BETA, OTHER]);
    assert_eq!(held_at(&rig, [BETA, GAME]), [filled("one"), values(&[])]);
    assert_eq!(rig.held_versions(), library(&[]));
}

#[test]
fn a_switch_asked_here_replaces_what_the_new_version_had() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    asked(&rig);
    assert_eq!(leaves(&rig, &[NIGHTLY], &[]), nightly());
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.kept_secrets(), [token_of(NIGHTLY, "one")].into());
}

#[test]
fn an_old_note_never_replaces_what_the_new_version_got_since() {
    type Follow = fn(&Rig);
    let ways: [Follow; 2] = [
        |rig| assert_eq!(leaves(rig, &[NIGHTLY], &[NIGHTLY]), Departure::Unclear),
        |rig| rig.read(&[NIGHTLY]),
    ];
    for follow in ways {
        let mut rig = rig();
        rig.read(&[GAME, NIGHTLY]);
        rig.fill(GAME, "one");
        noted_before_a_restart(&mut rig);
        rig.fill(NIGHTLY, "two");
        follow(&rig);
        rig.read(&[NIGHTLY]);
        let both = [filled("one"), filled("two")];
        assert_eq!(held_at(&rig, [GAME, NIGHTLY]), both);
        assert_eq!(rig.held_versions(), library(&[GAME]));
        assert_eq!(rig.saved.switches(HOST), BTreeMap::new());
    }
}

#[test]
fn a_refused_switch_replaces_nothing() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    asked(&rig);
    rig.saved.switch_was_refused(HOST, GAME);
    assert_eq!(leaves(&rig, &[NIGHTLY], &[]), Departure::Unclear);
    let both = [filled("one"), filled("two")];
    assert_eq!(held_at(&rig, [GAME, NIGHTLY]), both);
}

#[test]
fn a_switch_that_never_came_replaces_nothing_later() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    asked(&rig);
    rig.saved.switch_goes_on(HOST, GAME);
    rig.read(&[GAME]);
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(NIGHTLY, "two");
    assert_eq!(leaves(&rig, &[NIGHTLY], &[]), Departure::Unclear);
    let both = [filled("one"), filled("two")];
    assert_eq!(held_at(&rig, [GAME, NIGHTLY]), both);
}

#[test]
fn a_switch_of_another_client_takes_the_values_to_the_only_version_that_came() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    assert_eq!(leaves(&rig, &[NIGHTLY, OTHER], &[NIGHTLY]), nightly());
    assert_eq!(held_at(&rig, [NIGHTLY, GAME]), [filled("one"), values(&[])]);
}

#[test]
fn what_leaves_without_a_clear_successor_keeps_its_values() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    let there = [NIGHTLY, BETA];
    assert_eq!(leaves(&rig, &there, &there), Departure::Unclear);
    rig.read(&there);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held_versions(), library(&[GAME]));
}

#[test]
fn an_arrow_that_only_leaves_takes_its_values_with_it() {
    let rig = rig();
    rig.read(&[GAME, OTHER]);
    rig.fill(GAME, "one");
    assert_eq!(leaves(&rig, &[OTHER], &[]), Departure::Left);
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(rig.kept_secrets(), BTreeMap::new());
}

#[test]
fn a_removal_ends_the_note_of_a_switch() {
    let rig = rig();
    rig.read(&[GAME]);
    asked(&rig);
    rig.saved.forget(HOST, GAME).unwrap();
    assert_eq!(rig.saved.switches(HOST), BTreeMap::new());
}

#[test]
fn the_version_before_is_named_only_while_the_request_is_out() {
    let ends: [fn(&Rig); 2] = [
        |rig| rig.saved.switch_goes_on(HOST, GAME),
        |rig| rig.saved.switch_was_refused(HOST, GAME),
    ];
    for end in ends {
        let rig = rig();
        asked(&rig);
        let before = |row| rig.saved.switched_from(HOST, row);
        let found = [NIGHTLY, GAME, BETA].map(before);
        assert_eq!(found, [Some(GAME.into()), None, None]);
        end(&rig);
        assert_eq!(before(NIGHTLY), None);
    }
}
