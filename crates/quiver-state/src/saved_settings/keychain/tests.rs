use std::collections::BTreeMap;

use crate::saved_settings::tests::rig::*;
use crate::saved_settings::{SaveOutcome, SavedHost, SavedSettings, Secrets, NOTHING};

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
    rig.secrets.damage(&secret(GAME, "TOKEN"));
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
    assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::Saved);
    assert_eq!(rig.held(GAME), filled("new"));
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    let both = [token_of(GAME, "new"), token_of(NIGHTLY, "one")];
    assert_eq!(rig.secrets.all(), BTreeMap::from(both));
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

#[test]
fn one_damaged_secret_does_not_stop_the_others() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(OTHER, "two");
    rig.saved.save(HOST, OTHER, &old_key(), "old").unwrap();
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.saved.move_to(HOST, OTHER, UNRELATED).unwrap();
    rig.secrets.damage(&secret(GAME, "TOKEN"));
    assert_eq!(rig.save_token(BETA, "new"), SaveOutcome::Saved);
    rig.saved.save(HOST, UNRELATED, &old_key(), "").unwrap();
    let left = [
        token_of(GAME, "one"),
        token_of(BETA, "new"),
        token_of(UNRELATED, "two"),
    ];
    assert_eq!(rig.secrets.all(), BTreeMap::from(left));
}

#[test]
fn a_secret_that_cannot_be_deleted_does_not_stop_the_others() {
    let rig = rig();
    for arrow in [GAME, NIGHTLY] {
        rig.fill(arrow, "one");
    }
    rig.secrets.damage(&secret(NIGHTLY, "TOKEN"));
    for arrow in [GAME, NIGHTLY] {
        rig.saved.forget(HOST, arrow).unwrap();
    }
    rig.saved.settle(HOST);
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(rig.secrets.all(), left);
    rig.secrets.accept();
    rig.saved.settle(HOST);
    assert_eq!(rig.secrets.all(), BTreeMap::new());
}

#[test]
fn a_secret_cleared_or_removed_during_its_rename_does_not_come_back() {
    let clear = |saved: &SavedSettings| saved.save_ordinary(&secret(NIGHTLY, "TOKEN"), NOTHING);
    let remove = |saved: &SavedSettings| saved.forget_version(HOST, NIGHTLY);
    let changes: [fn(&SavedSettings) -> crate::Result<()>; 2] = [clear, remove];
    for change in changes {
        let rig = rig();
        rig.fill(GAME, "one");
        rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
        let saved = rig.saved.clone();
        rig.secrets.before_next_use(move || change(&saved).unwrap());
        rig.saved.settle(HOST);
        assert_eq!(rig.saved.of(HOST, NIGHTLY).keychain, BTreeMap::new());
        assert_eq!(rig.secrets.all(), BTreeMap::new());
    }
}

#[test]
fn a_secret_replaced_during_its_rename_does_not_pass_for_the_new_one() {
    let rig = rig();
    rig.fill(BETA, "two");
    rig.fill(GAME, "one");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    let saved = rig.saved.clone();
    rig.secrets
        .before_next_use(move || saved.switch_version(HOST, BETA, NIGHTLY).unwrap());
    rig.saved.settle(HOST);
    assert_eq!(rig.held(NIGHTLY), filled("two"));
    rig.saved.settle(HOST);
    assert_eq!(rig.held(NIGHTLY), filled("two"));
    let left = BTreeMap::from([token_of(NIGHTLY, "two")]);
    assert_eq!(rig.secrets.all(), left);
}

#[test]
fn an_account_is_on_the_list_to_delete_until_its_secret_is_recorded() {
    let rig = rig();
    let (file, account) = (rig.file.clone(), secret(GAME, "TOKEN"));
    let (tell, told) = std::sync::mpsc::channel();
    rig.secrets
        .before_next_use(move || tell.send(file.lock().get(HOST).cloned()).unwrap());
    rig.save_token(GAME, "one");
    let during: SavedHost = serde_json::from_value(told.recv().unwrap().unwrap()).unwrap();
    let expected = SavedHost {
        to_delete: [account].into(),
        ..SavedHost::default()
    };
    assert_eq!(during, expected);
    assert_eq!(rig.saved.read_host(HOST).unwrap().to_delete, [].into());
}
