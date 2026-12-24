use std::collections::BTreeMap;
use std::sync::{mpsc, Arc};

use serde_json::json;
use tokio::sync::oneshot;

use super::cleaning_queue::LONGEST_DELETION;
use crate::domain::VariableType;
use crate::saved_settings::tests::rig::*;
use crate::saved_settings::{
    hold, MemorySecrets, MemorySettingsFile, SaveOutcome, SavedArrow, SavedHost, SavedSettings,
    Secrets, UnsavedValues, NOTHING,
};
use crate::Error;

#[test]
fn a_new_secret_never_replaces_the_one_a_switch_took_along() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::Saved);
    let both = [token_of(NIGHTLY, "one"), token_of(GAME, "new")];
    assert_eq!(rig.kept_secrets(), BTreeMap::from(both));
}

#[test]
fn versions_that_traded_places_keep_their_secrets_and_take_new_ones() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    for (from, to) in [(GAME, BETA), (NIGHTLY, GAME), (BETA, NIGHTLY)] {
        rig.saved.move_to(HOST, from, to).unwrap();
    }
    let traded = [token_of(GAME, "two"), token_of(NIGHTLY, "one")];
    assert_eq!(rig.kept_secrets(), BTreeMap::from(traded));
    assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::Saved);
    let both = [token_of(GAME, "new"), token_of(NIGHTLY, "one")];
    assert_eq!(rig.kept_secrets(), BTreeMap::from(both));
}

#[test]
fn a_replaced_secret_never_stands_in_for_one_that_is_missing() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(NIGHTLY, "two");
    rig.saved.move_to(HOST, GAME, NIGHTLY).unwrap();
    let account = rig.account(HOST, NIGHTLY);
    rig.secrets.delete(&account).unwrap();
    assert_eq!(rig.held(NIGHTLY), values(&[("PORT", "1")]));
    assert_eq!(rig.kept_secrets(), BTreeMap::new());
}

#[test]
fn one_damaged_secret_does_not_stop_the_others() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(OTHER, "two");
    let account = rig.account(HOST, GAME);
    rig.secrets.damage(&account);
    for arrow in [GAME, OTHER] {
        rig.saved.forget(HOST, arrow).unwrap();
    }
    rig.clean();
    let damaged = BTreeMap::from([(account, "one".to_string())]);
    assert_eq!(rig.secrets.all(), damaged);
    assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::Saved);
    assert_eq!(rig.held(GAME), values(&[("TOKEN", "new")]));
    rig.secrets.accept();
    let left = BTreeMap::from([token_of(GAME, "new")]);
    assert_eq!(rig.kept_secrets(), left);
}

type Change = fn(&SavedSettings) -> crate::Result<()>;

#[test]
fn a_secret_cleared_or_removed_while_it_is_written_does_not_come_back() {
    let changes: [Change; 3] = [
        |saved| saved.put(&hold(&saved.writing), &secret(GAME, "TOKEN"), NOTHING),
        |saved| saved.forget(HOST, GAME),
        |saved| saved.keep_library(HOST, &library(&[OTHER]), &[]),
    ];
    for change in changes {
        let rig = rig();
        rig.read(&[GAME, OTHER], &[]);
        rig.save_token(GAME, "one");
        let saved = rig.saved.clone();
        rig.secrets.before_next_use(move || change(&saved).unwrap());
        assert_eq!(rig.save_token(GAME, "new"), SaveOutcome::Overtaken);
        assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
        assert_eq!(rig.held(GAME), BTreeMap::new());
        assert_eq!(rig.kept_secrets(), BTreeMap::new());
    }
}

#[test]
fn of_two_secrets_written_at_once_the_newer_one_stays() {
    let rig = rig();
    let saved = rig.saved.clone();
    let newer = move || {
        let save = async { saved.start_saving(HOST, GAME).save(&token(), "newer").await };
        tokio::runtime::Handle::current().block_on(save).unwrap();
    };
    rig.secrets.before_next_use(newer);
    assert_eq!(rig.save_token(GAME, "older"), SaveOutcome::Overtaken);
    let left = BTreeMap::from([token_of(GAME, "newer")]);
    assert_eq!(rig.kept_secrets(), left);
}

#[test]
fn a_switch_over_a_secret_that_is_being_written_wins() {
    let rig = rig();
    rig.fill(BETA, "two");
    let saved = rig.saved.clone();
    rig.secrets
        .before_next_use(move || saved.move_to(HOST, BETA, NIGHTLY).unwrap());
    assert_eq!(rig.save_token(NIGHTLY, "one"), SaveOutcome::Overtaken);
    let left = BTreeMap::from([token_of(NIGHTLY, "two")]);
    assert_eq!(rig.kept_secrets(), left);
}

#[test]
fn a_new_account_is_only_on_the_list_to_delete_until_its_secret_is_written() {
    let rig = rig();
    rig.save_token(GAME, "one");
    rig.clean();
    let mut before = rig.saved.read_host(HOST).unwrap();
    before.mark_not_saved(&secret(GAME, "TOKEN"));
    let file = rig.file.clone();
    let (tell, told) = mpsc::channel();
    rig.secrets
        .before_next_use(move || tell.send(file.lock().get(HOST).cloned()).unwrap());
    rig.save_token(GAME, "new");
    let during: SavedHost = serde_json::from_value(told.recv().unwrap().unwrap()).unwrap();
    let expected = SavedHost {
        to_delete: [rig.account(HOST, GAME)].into(),
        ..before
    };
    assert_eq!(during, expected);
    rig.clean();
    assert_eq!(rig.saved.read_host(HOST).unwrap().to_delete, [].into());
}

#[test]
fn a_clean_up_leaves_an_account_alone_while_it_is_written() {
    let rig = rig();
    let saved = rig.saved.clone();
    let (tell, told) = mpsc::channel();
    rig.secrets.before_next_use(move || {
        saved.forget(HOST, GAME).unwrap();
        tokio::runtime::Handle::current().block_on(saved.delete_unused(HOST));
        let listed = saved.read_host(HOST).unwrap().to_delete;
        tell.send(listed.len()).unwrap();
    });
    rig.save_token(GAME, "one");
    assert_eq!(told.recv(), Ok(1));
    assert_eq!(rig.kept_secrets(), BTreeMap::new());
}

#[test]
fn a_run_has_the_value_that_is_still_being_written() {
    let rig = rig();
    let (saved, name) = (rig.saved.clone(), secret(GAME, "TOKEN"));
    let (tell, told) = mpsc::channel();
    rig.secrets.before_next_use(move || {
        let variables = [token()];
        let values = saved.values_for_run(HOST, GAME, &variables);
        let values = tokio::runtime::Handle::current().block_on(values);
        tell.send((values, saved.is_for_next_run(&name))).unwrap();
    });
    rig.save_token(GAME, "one");
    let expected = (Ok(values(&[("TOKEN", "one")])), false);
    assert_eq!(told.recv(), Ok(expected));
}

#[test]
fn two_runs_that_need_the_same_secret_ask_for_it_once() {
    let rig = rig();
    rig.fill(GAME, "one");
    let before = rig.secrets.reads();
    let (go, wait_go) = mpsc::channel::<()>();
    rig.secrets.before_next_use(move || wait_go.recv().unwrap());
    let variables = [port(), token()];
    let run = || rig.saved.values_for_run(HOST, GAME, &variables);
    let answers = rig.wait(async { tokio::join!(run(), run(), async { go.send(()).unwrap() }) });
    assert_eq!(
        (answers.0, answers.1),
        (Ok(filled("one")), Ok(filled("one")))
    );
    assert_eq!(rig.secrets.reads(), before + 1);
}

#[test]
fn a_run_has_the_secret_that_was_typed_while_it_waited_for_the_old_one() {
    let rig = rig();
    rig.fill(GAME, "one");
    let saved = rig.saved.clone();
    rig.secrets.before_next_use(move || {
        let save = async { saved.start_saving(HOST, GAME).save(&token(), "new").await };
        tokio::runtime::Handle::current().block_on(save).unwrap();
    });
    assert_eq!(rig.held(GAME), filled("new"));
}

#[test]
fn an_old_secret_stays_until_the_file_names_the_new_one() {
    let rig = rig();
    rig.save_token(GAME, "one");
    let before = rig.file.lock().clone();
    let file = rig.file.clone();
    rig.secrets.before_next_use(move || {
        file.lock().insert(HOST.into(), "broken".into());
    });
    let answer = rig.save(&token(), "new");
    assert!(matches!(answer, Err(Error::SettingsFile(_))));
    assert!(rig.saved.is_for_next_run(&secret(GAME, "TOKEN")));
    rig.clean();
    assert_eq!(rig.secrets.all().len(), 2);
    *rig.file.lock() = before;
    let old = rig.secrets.get(&rig.account(HOST, GAME));
    assert_eq!(old, Ok(Some("one".into())));
}

fn was_ordinary() -> Rig {
    let rig = rig();
    let ordinary = variable("TOKEN", VariableType::String, None);
    rig.save(&ordinary, "one").unwrap();
    rig
}

#[test]
fn a_value_that_became_sensitive_stays_in_the_file_until_the_keychain_has_it() {
    let rig = was_ordinary();
    let before = rig.saved.of(HOST, GAME);
    let file = rig.file.clone();
    let (tell, told) = mpsc::channel();
    rig.secrets.before_next_use(move || {
        tell.send(file.lock()[HOST]["arrows"][GAME].clone())
            .unwrap()
    });
    rig.secrets.refuse();
    rig.protect();
    let during: SavedArrow = serde_json::from_value(told.recv().unwrap()).unwrap();
    assert_eq!((&during, &rig.saved.of(HOST, GAME)), (&before, &before));
    assert!(rig.saved.store().read(UnsavedValues::is_empty));
    let sent = Ok(values(&[("TOKEN", "one")]));
    assert_eq!(rig.for_run(GAME, &[token()]), sent);
    rig.until_nothing_is_written();
    rig.secrets.accept();
    rig.protect();
    let kept = BTreeMap::from([token_of(GAME, "one")]);
    assert_eq!(rig.kept_secrets(), kept);
    assert_eq!(rig.saved.of(HOST, GAME).values, BTreeMap::new());
}

#[test]
fn a_value_that_became_sensitive_stays_when_the_file_fails() {
    let rig = was_ordinary();
    let before = rig.file.lock().clone();
    let file = rig.file.clone();
    rig.secrets.before_next_use(move || {
        file.lock().insert(HOST.into(), "broken".into());
    });
    let name = secret(GAME, "TOKEN");
    let moving = async { rig.saved.protect(&name).unwrap().unwrap().await };
    let ended = rig.wait(moving).unwrap();
    assert!(matches!(ended, Err(Error::SettingsFile(_))));
    assert!(rig.saved.store().read(UnsavedValues::is_empty));
    *rig.file.lock() = before;
    let sent = Ok(values(&[("TOKEN", "one")]));
    assert_eq!(rig.for_run(GAME, &[token()]), sent);
}

#[test]
fn a_value_that_became_sensitive_stays_when_the_keychain_panics() {
    let rig = was_ordinary();
    rig.secrets.before_next_use(|| panic!("the keychain broke"));
    let name = secret(GAME, "TOKEN");
    let moving = async { rig.saved.protect(&name).unwrap().unwrap().await };
    let ended = rig.wait(moving).unwrap();
    assert!(matches!(ended, Err(Error::Backend(_))));
    let sent = Ok(values(&[("TOKEN", "one")]));
    assert_eq!(rig.for_run(GAME, &[token()]), sent);
    assert_eq!(rig.saved.of(HOST, GAME).values, values(&[("TOKEN", "one")]));
}

#[test]
fn a_newer_value_is_never_replaced_by_the_one_that_became_sensitive() {
    let rig = was_ordinary();
    let saved = rig.saved.clone();
    rig.secrets.before_next_use(move || {
        let save = async { saved.start_saving(HOST, GAME).save(&token(), "new").await };
        tokio::runtime::Handle::current().block_on(save).unwrap();
    });
    rig.protect();
    let kept = BTreeMap::from([token_of(GAME, "new")]);
    assert_eq!(rig.kept_secrets(), kept);
}

#[test]
fn a_silent_deletion_does_not_hold_up_a_value_that_became_sensitive() {
    let rig = was_ordinary();
    rig.save_on(HOST, OTHER, &token(), "two").unwrap();
    rig.clean();
    rig.saved.forget(HOST, OTHER).unwrap();
    let (open, is_open) = oneshot::channel();
    let (answer, answered) = mpsc::channel::<()>();
    rig.secrets.before_next_use(move || {
        open.send(()).unwrap();
        answered.recv().ok();
    });
    let name = secret(GAME, "TOKEN");
    rig.wait(async {
        let cleaned = rig.saved.clean_up(HOST);
        is_open.await.unwrap();
        let moving = rig.saved.protect(&name).unwrap().unwrap();
        moving.await.unwrap().unwrap();
        answer.send(()).unwrap();
        cleaned.await.unwrap();
    });
    let kept = BTreeMap::from([token_of(GAME, "one")]);
    assert_eq!(rig.kept_secrets(), kept);
}

#[tokio::test(start_paused = true)]
async fn a_deletion_that_is_never_answered_stops_none_behind_it() {
    let (file, secrets) = (MemorySettingsFile::default(), MemorySecrets::default());
    let accounts = [GAME, NIGHTLY, OTHER].map(|arrow| secret(arrow, "TOKEN"));
    for account in &accounts {
        secrets.set(account, "one").unwrap();
    }
    let listed = SavedHost {
        to_delete: accounts.into(),
        ..SavedHost::default()
    };
    let listed = serde_json::to_value(listed).unwrap();
    file.lock().insert(HOST.into(), listed);
    let saved = SavedSettings::new(Arc::new(file), Arc::new(secrets.clone()));
    let (open, is_open) = oneshot::channel();
    let (answer, answered) = mpsc::channel::<()>();
    secrets.before_next_use(move || {
        open.send(()).unwrap();
        answered.recv().ok();
    });
    let after_the_start = saved.clean_up_every_host();
    is_open.await.unwrap();
    let after_a_change = saved.clean_up(HOST);
    tokio::time::advance(LONGEST_DELETION).await;
    after_the_start.await.unwrap();
    after_a_change.await.unwrap();
    let left = BTreeMap::from([token_of(NIGHTLY, "one")]);
    assert_eq!(secrets.all(), left);
    answer.send(()).unwrap();
}

#[test]
fn an_account_that_a_kept_copy_names_is_never_deleted() {
    let rig = rig();
    rig.fill(GAME, "one");
    rig.fill(OTHER, "two");
    let named = rig.account(HOST, GAME);
    let copy = json!({"arrows": {GAME: {"accounts": {"TOKEN": named.arrow}}}});
    rig.file.lock().insert("local.unreadable-1".into(), copy);
    rig.saved.forget(HOST, GAME).unwrap();
    rig.saved.forget(HOST, OTHER).unwrap();
    rig.clean();
    assert_eq!(rig.secrets.all(), BTreeMap::from([(named, "one".into())]));
    rig.file.lock().remove("local.unreadable-1");
    rig.clean();
    assert_eq!(rig.secrets.all(), BTreeMap::new());
}
