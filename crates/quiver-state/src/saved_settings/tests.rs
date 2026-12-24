mod library;

use serde_json::json;

use super::*;
use crate::arrow_details::variable_form::FieldError;
use crate::domain::{ConsentPermission, DownloadJob, DownloadStage, VariableType, INTERNET};

const HOST: &str = "local";
const GAME: &str = "game@stable";
const NIGHTLY: &str = "game@nightly";

struct Rig {
    file: MemorySettingsFile,
    secrets: MemorySecrets,
    saved: SavedSettings,
}

fn rig() -> Rig {
    let (file, secrets) = (MemorySettingsFile::default(), MemorySecrets::default());
    let saved = SavedSettings::new(Arc::new(file.clone()), Arc::new(secrets.clone()));
    Rig {
        file,
        secrets,
        saved,
    }
}

fn variable(
    name: &str,
    var_type: VariableType,
    sensitive: Option<bool>,
) -> ArrowVariable {
    ArrowVariable {
        name: name.into(),
        description: String::new(),
        var_type,
        default: None,
        values: None,
        min: None,
        max: Some(65535.0),
        sensitive,
    }
}

fn port() -> ArrowVariable {
    variable("PORT", VariableType::Number, None)
}

fn token() -> ArrowVariable {
    variable("TOKEN", VariableType::String, Some(true))
}

fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).into(), (*value).into()))
        .collect()
}

fn secret(
    arrow: &str,
    variable: &str,
) -> SecretName {
    SecretName::new(HOST, arrow, variable)
}

fn port_permission() -> Vec<ConsentPermission> {
    vec![ConsentPermission {
        kind: INTERNET.into(),
        arrow: GAME.into(),
        ports: vec!["GAME_PORT".into()],
    }]
}

impl Rig {
    fn save(
        &self,
        variable: &ArrowVariable,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        self.saved.save(HOST, GAME, variable, value)
    }

    fn for_run(
        &self,
        arrow: &str,
        variables: &[ArrowVariable],
    ) -> crate::Result<BTreeMap<String, String>> {
        self.saved.values_for_run(HOST, arrow, variables)
    }
}

#[test]
fn an_ordinary_value_is_in_the_file_and_a_sensitive_one_only_in_the_keychain() {
    let rig = rig();
    assert_eq!(rig.save(&port(), "25565"), Ok(SaveOutcome::Saved));
    assert_eq!(rig.save(&token(), "hunter2"), Ok(SaveOutcome::Saved));
    assert_eq!(
        rig.file.lock().get(HOST),
        Some(&json!({
            "arrows": {GAME: {
                "values": {"PORT": "25565"},
                "keychain": {"TOKEN": GAME},
                "allowed": {},
                "switched": false,
            }},
            "to_delete": [],
            "library": [],
            "held": [],
        }))
    );
    assert_eq!(
        rig.secrets.all(),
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
    rig.saved.run_accepted(HOST, GAME, &[]);
    assert!(rig.saved.is_for_next_run(&secret(GAME, "TOKEN")));
    rig.saved.run_accepted(HOST, GAME, &["TOKEN".into()]);
    assert_eq!(rig.for_run(GAME, &[token()]), Ok(values(&[])));
}

#[test]
fn a_new_secret_the_keychain_refuses_replaces_the_old_one_for_good() {
    let rig = rig();
    rig.save(&token(), "old").unwrap();
    rig.secrets.refuse();
    assert_eq!(rig.save(&token(), "new"), Ok(SaveOutcome::ForNextRun));
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    rig.saved.run_accepted(HOST, GAME, &["TOKEN".into()]);
    rig.secrets.accept();
    assert_eq!(rig.for_run(GAME, &[token()]), Ok(values(&[])));
    rig.saved.settle(HOST);
    assert_eq!(rig.secrets.all(), BTreeMap::new());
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
    assert_eq!(rig.secrets.all(), BTreeMap::new());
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
    assert_eq!(rig.saved.of(HOST, GAME).values, BTreeMap::new());
    assert_eq!(rig.secrets.all().len(), 1);
}

#[test]
fn a_switch_moves_everything_and_drops_what_the_new_version_lacks() {
    let rig = rig();
    let old = variable("OLD", VariableType::String, None);
    let old_token = variable("OLD_TOKEN", VariableType::String, Some(true));
    rig.save(&port(), "1").unwrap();
    rig.save(&old, "x").unwrap();
    rig.save(&token(), "hunter2").unwrap();
    rig.save(&old_token, "y").unwrap();
    rig.saved
        .allow(HOST, GAME, "_execute", &port_permission())
        .unwrap();

    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.saved.forget(HOST, GAME).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(
        rig.for_run(NIGHTLY, &[port(), token()]),
        Ok(values(&[("PORT", "1"), ("TOKEN", "hunter2")]))
    );
    assert_eq!(
        rig.saved.of(HOST, NIGHTLY),
        SavedArrow {
            values: values(&[("PORT", "1")]),
            keychain: values(&[("TOKEN", NIGHTLY)]),
            allowed: BTreeMap::from([("_execute".into(), port_permission())]),
            switched: false,
        }
    );
    assert_eq!(
        rig.secrets.all(),
        BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "hunter2".to_string())])
    );
}

#[test]
fn a_switch_while_the_keychain_is_locked_catches_up_later() {
    let rig = rig();
    rig.save(&token(), "hunter2").unwrap();
    rig.secrets.refuse();
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(
        rig.saved.of(HOST, NIGHTLY).keychain,
        values(&[("TOKEN", GAME)])
    );
    rig.secrets.accept();
    rig.saved.settle(HOST);
    assert_eq!(
        rig.secrets.all(),
        BTreeMap::from([(secret(NIGHTLY, "TOKEN"), "hunter2".to_string())])
    );
}

#[test]
fn a_value_kept_for_the_next_run_follows_a_switch() {
    let rig = rig();
    rig.secrets.refuse();
    rig.save(&token(), "hunter2").unwrap();
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    assert_eq!(
        rig.for_run(NIGHTLY, &[token()]),
        Ok(values(&[("TOKEN", "hunter2")]))
    );
}

#[test]
fn leaving_the_library_deletes_all_of_it_and_retries_a_refused_keychain() {
    let rig = rig();
    rig.save(&port(), "1").unwrap();
    rig.save(&token(), "hunter2").unwrap();
    rig.secrets.refuse();
    rig.saved.forget(HOST, GAME).unwrap();
    rig.saved.settle(HOST);
    assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
    assert_eq!(rig.secrets.all().len(), 1);
    rig.secrets.accept();
    rig.saved.settle(HOST);
    assert_eq!(rig.secrets.all(), BTreeMap::new());
}

#[test]
fn a_switch_that_ended_while_desktop_was_away_is_found_once() {
    let rig = rig();
    rig.save(&port(), "1").unwrap();
    let job = DownloadJob {
        namespace: GAME.into(),
        switch_to: Some(NIGHTLY.into()),
        stage: DownloadStage::Done,
        ..DownloadJob::default()
    };
    let jobs = [job];
    let missed = |library: &[&str]| {
        rig.saved
            .missed_switches(HOST, &jobs, |arrow| library.contains(&arrow))
    };
    assert_eq!(missed(&[GAME]), []);
    assert_eq!(missed(&[NIGHTLY]), [(GAME, NIGHTLY)]);
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    assert_eq!(missed(&[NIGHTLY]), []);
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
