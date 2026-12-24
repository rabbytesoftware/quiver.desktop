use super::library::{filled, BETA};
use super::*;

fn old_key() -> ArrowVariable {
    variable("OLD_KEY", VariableType::String, Some(true))
}

#[test]
fn a_secret_the_loser_kept_for_its_next_run_goes_too() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.secrets.refuse();
    for variable in [token(), old_key()] {
        rig.saved.save(HOST, NIGHTLY, &variable, "two").unwrap();
    }
    rig.secrets.accept();
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(
        rig.for_run(NIGHTLY, &[port(), token(), old_key()]),
        Ok(filled("one"))
    );
    assert!(!rig.saved.is_for_next_run(&secret(NIGHTLY, "TOKEN")));
    let left = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
    assert_eq!(rig.secrets.all(), left);
}

#[test]
fn a_secret_of_the_loser_that_still_waits_for_its_new_account_goes_too() {
    let rig = rig();
    rig.fill(BETA, "two");
    rig.saved.move_to(HOST, BETA, NIGHTLY).unwrap();
    rig.fill(GAME, "one");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    let left = BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "one".to_string())]);
    assert_eq!(rig.secrets.all(), left);
}

#[test]
fn a_version_without_values_replaces_nothing() {
    let rig = rig();
    rig.save(&port(), "1").unwrap();
    rig.save(&port(), "").unwrap();
    rig.fill(NIGHTLY, "two");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(rig.held(NIGHTLY), filled("two"));
}
