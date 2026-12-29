use super::*;
use crate::saved_settings::tests::rig::*;
use crate::saved_settings::SavedArrow;

#[test]
fn a_switch_nobody_noted_takes_the_values_along() {
    let rig = rig();
    rig.read(&[GAME, OTHER]);
    rig.fill(GAME, "one");
    rig.read(&[NIGHTLY, OTHER]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.held(GAME), values(&[]));
    assert_eq!(rig.known(), library(&[NIGHTLY, OTHER]));
    let moved = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
    assert_eq!(rig.kept_secrets(), moved);
}

#[test]
fn a_removed_version_keeps_its_values_while_another_is_there() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
    assert_eq!(rig.known(), library(&[NIGHTLY]));
    assert_eq!(rig.held_versions(), library(&[GAME]));
    rig.read(&[GAME, NIGHTLY]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.known(), library(&[GAME, NIGHTLY]));
    assert_eq!(rig.held_versions(), library(&[]));
}

#[test]
fn a_held_version_does_not_hold_up_the_switch_of_another() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY]);
    rig.read(&[BETA]);
    assert_eq!(rig.held(BETA), filled("two"));
    assert_eq!(rig.held(NIGHTLY), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held_versions(), library(&[GAME]));
}

#[test]
fn a_version_added_later_does_not_take_over_what_is_held() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY]);
    rig.read(&[NIGHTLY, BETA]);
    assert_eq!(rig.held(BETA), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held_versions(), library(&[GAME]));
}

#[test]
fn a_held_version_goes_with_the_last_one_even_when_that_was_removed_live() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY, OTHER]);
    rig.fill(GAME, "one");
    rig.read(&[NIGHTLY, OTHER]);
    rig.saved.forget(HOST, NIGHTLY).unwrap();
    rig.read(&[OTHER]);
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
        rig.read(&[GAME, NIGHTLY]);
        rig.fill(GAME, "one");
        rig.read(&[NIGHTLY]);
        assert_eq!(rig.held_versions(), library(&[GAME]));
        change(&rig).unwrap();
        assert_eq!(rig.held_versions(), library(&[]));
    }
}

#[test]
fn values_never_replace_what_the_new_version_has() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY]);
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
}

#[test]
fn nothing_moves_when_it_is_not_clear_where_to() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.read(&[BETA]);
    assert_eq!(rig.held(BETA), values(&[]));
    assert_eq!(rig.held(GAME), filled("one"));
    assert_eq!(rig.held(NIGHTLY), filled("two"));
}

#[test]
fn a_version_that_had_nothing_does_not_hold_up_a_later_switch() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.fill(NIGHTLY, "two");
    rig.read(&[NIGHTLY]);
    assert_eq!(rig.known(), library(&[NIGHTLY]));
    rig.read(&[BETA]);
    assert_eq!(rig.held(BETA), filled("two"));
}

#[test]
fn when_no_version_is_left_everything_is_forgotten() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY, OTHER]);
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.fill(OTHER, "three");
    rig.read(&[NIGHTLY, OTHER]);
    rig.read(&[OTHER]);
    assert_eq!(rig.held(GAME), values(&[]));
    assert_eq!(rig.held(NIGHTLY), values(&[]));
    assert_eq!(rig.held(OTHER), filled("three"));
    let left = BTreeMap::from([(secret(OTHER, "TOKEN"), "three".to_string())]);
    assert_eq!(rig.kept_secrets(), left);
    assert_eq!(rig.known(), library(&[OTHER]));
}

#[test]
fn values_move_to_a_version_that_has_only_a_mark() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    rig.mark(NIGHTLY, &["TOKEN"]);
    rig.read(&[NIGHTLY]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(rig.held_versions(), library(&[]));
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.kept_secrets(), left);
}

#[test]
fn a_missing_version_with_only_a_mark_is_not_held() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.mark(GAME, &["TOKEN"]);
    rig.read(&[NIGHTLY]);
    assert_eq!(rig.held_versions(), library(&[]));
}

#[test]
fn values_move_to_a_version_that_has_only_an_answer() {
    let rig = rig();
    rig.read(&[GAME]);
    rig.fill(GAME, "one");
    rig.saved
        .allow(HOST, NIGHTLY, "_execute", &port_permission())
        .unwrap();
    rig.read(&[NIGHTLY]);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(rig.held_versions(), library(&[]));
}

#[test]
fn a_missing_version_with_only_an_answer_is_not_held_and_its_answer_stays() {
    let rig = rig();
    rig.read(&[GAME, NIGHTLY]);
    rig.saved
        .allow(HOST, GAME, "_execute", &port_permission())
        .unwrap();
    rig.read(&[NIGHTLY]);
    assert_eq!(rig.held_versions(), library(&[]));
    assert_eq!(rig.saved.allowed(HOST, GAME, "_execute"), port_permission());
}

#[test]
fn an_arrow_that_is_taken_back_keeps_its_values_and_one_that_is_removed_does_not() {
    type Leaves = fn(&Rig);
    let leaves: [Leaves; 2] = [
        |rig| rig.saved.forget(HOST, GAME).unwrap(),
        |rig| rig.read(&[OTHER]),
    ];
    for leave in leaves {
        for (is_taken_back, wanted) in [(true, filled("one")), (false, values(&[]))] {
            let rig = rig();
            rig.fill(GAME, "one");
            rig.read(&[GAME, OTHER]);
            if is_taken_back {
                rig.saved.keep_when_taken_back(HOST, GAME);
            }
            leave(&rig);
            assert_eq!(rig.held(GAME), wanted);
            rig.read(&[GAME, OTHER]);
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
    rig.read(&[GAME]);
    rig.saved.was_not_taken_back(HOST, GAME);
    rig.saved.forget(HOST, GAME).unwrap();
    assert_eq!(rig.held(GAME), values(&[]));
}
