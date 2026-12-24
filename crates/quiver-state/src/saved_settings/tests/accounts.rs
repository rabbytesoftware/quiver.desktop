use super::library::{filled, BETA};
use super::*;

fn token_of(
    arrow: &str,
    password: &str,
) -> (SecretName, String) {
    (secret(arrow, "TOKEN"), password.to_string())
}

impl Rig {
    fn save_token(
        &self,
        arrow: &str,
        password: &str,
    ) -> SaveOutcome {
        self.saved.save(HOST, arrow, &token(), password).unwrap()
    }
}

#[test]
fn a_new_secret_waits_until_the_switched_version_has_its_own_account() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::Saved);
    let both = [token_of(NIGHTLY, "one"), token_of(GAME, "new")];
    assert_eq!(rig.secrets.all(), BTreeMap::from(both));
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(
        rig.for_run(GAME, &[token()]),
        Ok(values(&[("TOKEN", "new")]))
    );
}

#[test]
fn a_new_secret_is_kept_for_the_next_run_when_the_account_cannot_be_freed() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.secrets.refuse_to_read(&secret(GAME, "TOKEN"));
    assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::ForNextRun);
    let left = BTreeMap::from([token_of(GAME, "one")]);
    assert_eq!(rig.secrets.all(), left);
    assert_eq!(
        rig.for_run(GAME, &[token()]),
        Ok(values(&[("TOKEN", "new")]))
    );
    rig.secrets.accept();
    rig.saved.settle(HOST);
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.secrets.all(), left);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
}

#[test]
fn a_chain_of_switches_never_writes_over_a_secret_that_still_has_to_move() {
    let rig = rig();
    rig.fill(BETA, "one");
    rig.fill(GAME, "two");
    rig.saved.move_to(HOST, BETA, NIGHTLY).unwrap();
    rig.saved.move_to(HOST, GAME, BETA).unwrap();
    rig.saved.settle(HOST);
    let both = [token_of(NIGHTLY, "one"), token_of(BETA, "two")];
    assert_eq!(rig.secrets.all(), BTreeMap::from(both));
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.held(BETA), filled("two"));
}

#[test]
fn two_versions_that_traded_places_keep_their_secrets() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.saved.move_to(HOST, GAME, BETA).unwrap();
    rig.saved.move_to(HOST, NIGHTLY, GAME).unwrap();
    rig.saved.move_to(HOST, BETA, NIGHTLY).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(rig.held(GAME), filled("two"));
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::ForNextRun);
    rig.saved.settle(HOST);
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.secrets.all(), left);
}

#[test]
fn a_replaced_secret_goes_when_the_version_leaves_before_the_rename() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.saved.forget(HOST, NIGHTLY).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(rig.secrets.all(), BTreeMap::new());
}

#[test]
fn a_replaced_secret_never_stands_in_for_one_that_is_missing() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.secrets.delete(&secret(GAME, "TOKEN")).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(rig.secrets.all(), BTreeMap::new());
    assert_eq!(rig.held(NIGHTLY), values(&[("PORT", "1")]));
}
