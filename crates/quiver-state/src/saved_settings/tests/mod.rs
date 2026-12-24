pub(super) mod rig;

use serde_json::json;

use self::rig::*;
use std::collections::BTreeMap;

use super::*;
use crate::arrow_details::variable_form::FieldError;
use crate::domain::VariableType;

#[test]
fn an_ordinary_value_is_in_the_file_and_a_sensitive_one_only_in_the_keychain() {
    let rig = rig();
    assert_eq!(rig.save(&port(), "25565"), Ok(SaveOutcome::Saved));
    assert_eq!(rig.save(&token(), "hunter2"), Ok(SaveOutcome::Saved));
    let account = rig.account(HOST, GAME).arrow;
    assert_eq!(
        rig.file.lock().get(HOST),
        Some(&json!({
            "arrows": {GAME: {
                "values": {"PORT": "25565"},
                "accounts": {"TOKEN": account},
                "allowed": {},
                "switched": false,
            }},
            "to_delete": [],
            "library": [],
            "held": [],
            "finished_switches": [],
            "being_removed": false,
        }))
    );
    assert_eq!(
        rig.kept_secrets(),
        BTreeMap::from([(secret(GAME, "TOKEN"), "hunter2".to_string())])
    );
    assert_eq!(
        rig.for_run(GAME, &[port(), token()]),
        Ok(values(&[("PORT", "25565"), ("TOKEN", "hunter2")]))
    );
    assert_eq!(rig.saved.of("another-host", GAME), SavedArrow::default());
}

#[test]
fn a_value_outside_the_limits_is_not_saved() {
    let rig = rig();
    assert_eq!(
        rig.save(&port(), "70000"),
        Err(Error::InvalidValue(FieldError::AboveMax(65535.0)))
    );
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
}

#[test]
fn a_refused_keychain_keeps_the_value_for_the_next_run_and_out_of_the_file() {
    let rig = rig();
    rig.secrets.refuse();
    assert_eq!(rig.save(&token(), "hunter2"), Ok(SaveOutcome::ForNextRun));
    assert!(rig.saved.is_for_next_run(&secret(GAME, "TOKEN")));
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(
        rig.for_run(GAME, &[token()]),
        Ok(values(&[("TOKEN", "hunter2")]))
    );
    let sent = values(&[("TOKEN", "hunter2")]);
    rig.saved.run_accepted(HOST, GAME, &[], &sent);
    let other = values(&[("TOKEN", "older")]);
    rig.saved
        .run_accepted(HOST, GAME, &["TOKEN".into()], &other);
    assert!(rig.saved.is_for_next_run(&secret(GAME, "TOKEN")));
    rig.saved.run_accepted(HOST, GAME, &["TOKEN".into()], &sent);
    assert_eq!(rig.for_run(GAME, &[token()]), Ok(values(&[])));
}

#[test]
fn a_new_secret_the_keychain_refuses_replaces_the_old_one_for_good() {
    let rig = rig();
    rig.save(&token(), "old").unwrap();
    rig.secrets.refuse();
    assert_eq!(rig.save(&token(), "new"), Ok(SaveOutcome::ForNextRun));
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    let sent = values(&[("TOKEN", "new")]);
    rig.saved.run_accepted(HOST, GAME, &["TOKEN".into()], &sent);
    rig.secrets.accept();
    assert_eq!(rig.for_run(GAME, &[token()]), Ok(values(&[])));
    assert_eq!(rig.kept_secrets(), BTreeMap::new());
}

#[test]
fn a_run_is_not_sent_without_a_value_the_keychain_refuses_to_read() {
    let rig = rig();
    rig.save(&token(), "hunter2").unwrap();
    rig.secrets.refuse();
    assert_eq!(
        rig.for_run(GAME, &[token()]),
        Err(Error::Keychain {
            variable: "TOKEN".into(),
            message: "the keychain is locked".into(),
        })
    );
}

#[test]
fn clearing_a_field_removes_the_value_where_it_was() {
    let rig = rig();
    rig.save(&port(), "1").unwrap();
    rig.save(&token(), "hunter2").unwrap();
    rig.save(&port(), "").unwrap();
    rig.save(&token(), "").unwrap();
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(rig.kept_secrets(), BTreeMap::new());
}

#[test]
fn a_value_that_became_sensitive_leaves_the_file_with_the_next_run() {
    let rig = rig();
    let ordinary = variable("TOKEN", VariableType::String, None);
    rig.save(&ordinary, "hunter2").unwrap();
    assert_eq!(
        rig.for_run(GAME, &[token()]),
        Ok(values(&[("TOKEN", "hunter2")]))
    );
    let kept = BTreeMap::from([token_of(GAME, "hunter2")]);
    assert_eq!(rig.kept_secrets(), kept);
    assert_eq!(rig.saved.of(HOST, GAME).values, BTreeMap::new());
}

#[test]
fn a_yes_is_kept_for_its_method_until_it_is_taken_back() {
    let rig = rig();
    assert!(!rig.saved.has_allowed(HOST, GAME));
    rig.saved
        .allow(HOST, GAME, "_execute", &port_permission())
        .unwrap();
    assert_eq!(rig.saved.allowed(HOST, GAME, "_execute"), port_permission());
    assert_eq!(rig.saved.allowed(HOST, GAME, "backup"), []);
    assert_eq!(rig.saved.allowed("another-host", GAME, "_execute"), []);
    rig.saved.take_back(HOST, GAME).unwrap();
    assert!(!rig.saved.has_allowed(HOST, GAME));
}

#[test]
fn a_file_that_cannot_be_read_is_never_overwritten() {
    let rig = rig();
    rig.file.lock().insert(HOST.into(), json!("broken"));
    assert!(matches!(
        rig.save(&port(), "1"),
        Err(Error::SettingsFile(_))
    ));
    assert_eq!(rig.file.lock().get(HOST), Some(&json!("broken")));
}

#[test]
fn a_newer_value_is_never_replaced_by_the_one_that_became_sensitive() {
    let rig = rig();
    let ordinary = variable("TOKEN", VariableType::String, None);
    rig.save(&ordinary, "old").unwrap();
    rig.for_run(GAME, &[token()]).unwrap();
    rig.save_token(GAME, "new");
    let kept = BTreeMap::from([token_of(GAME, "new")]);
    assert_eq!(rig.kept_secrets(), kept);
}

#[test]
fn a_secret_in_an_account_with_the_name_of_its_arrow_is_still_read_and_replaced() {
    let rig = rig();
    let account = secret(GAME, "TOKEN");
    rig.secrets.set(&account, "one").unwrap();
    let written_before = json!({
        "arrows": {NIGHTLY: {"values": {"PORT": "1"}, "keychain": {"TOKEN": GAME}}},
        "to_delete": [account],
        "library": [NIGHTLY],
    });
    rig.file.lock().insert(HOST.into(), written_before);
    rig.clean();
    assert_eq!(rig.held(NIGHTLY), filled("one"));
    rig.save_token(NIGHTLY, "new");
    assert_eq!(rig.held(NIGHTLY), filled("new"));
    let kept = BTreeMap::from([token_of(NIGHTLY, "new")]);
    assert_eq!(rig.kept_secrets(), kept);
}
