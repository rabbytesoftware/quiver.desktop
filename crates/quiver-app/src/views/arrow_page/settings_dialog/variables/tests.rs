use std::sync::Arc;

use gpui::{Focusable, TestAppContext};
use quiver_state::arrow_details::variable_form::SecretState;
use quiver_state::queries::keys::arrow_detail_key;
use quiver_state::saved_settings::{
    MemorySecrets, MemorySettingsFile, SavedSettings, SettingsFile,
};
use quiver_state::store::ArrowStore;
use quiver_ui::install_menu;
use serde_json::{json, Value};

use crate::views::alert_in_hand::AlertInHand;
use crate::views::arrow_page::settings_dialog::testing::{
    dialog_of, is_changed, is_open, save, saved, token, turn_to, type_in, ALONE, APPLY, CANCEL,
    HOST,
};
use crate::views::arrow_page::settings_dialog::{close, SettingsSection, CLOSE};
use crate::views::arrow_page::testing::{declare, shown, shown_by_name, shown_saving, Rig};
use crate::views::refused::testing::is_told_alone;
use crate::views::starting::testing::{keep, press, wait_for, PicksTheLast, GAME};

const NIGHTLY: &str = "github.com/acme/game@nightly";
const LEFT: &str = "The arrow was removed or switched to another version.";

#[gpui::test]
async fn what_is_typed_is_saved_with_save_only(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    assert_eq!(rig.window.debug_bounds(APPLY), None);
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    assert!(is_changed(&rig));
    press(rig.window, CANCEL);
    assert!(!is_changed(&rig));
    assert_eq!(saved(&rig, "NAME"), None);
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    save(&mut rig).await;
    assert_eq!(saved(&rig, "NAME").as_deref(), Some("Arena"));
}

#[gpui::test]
async fn a_value_out_of_range_cannot_be_saved(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.slots", "80");
    press(rig.window, APPLY);
    rig.window.run_until_parked();
    assert_eq!(saved(&rig, "SLOTS"), None);
    assert!(is_changed(&rig));
}

#[gpui::test]
async fn a_switch_and_a_choice_are_saved_too(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
    turn_to(&mut rig, SettingsSection::Variables).await;
    press(rig.window, "arrow.settings.value.open");
    press(rig.window, "arrow.settings.value.mode");
    save(&mut rig).await;
    assert_eq!(saved(&rig, "MODE").as_deref(), Some("hard"));
    assert_eq!(saved(&rig, "OPEN").as_deref(), Some("true"));
}

#[gpui::test]
async fn a_secret_can_be_shown_while_it_is_typed_and_cleared_once_saved(cx: &mut TestAppContext) {
    const REVEAL: &str = "arrow.settings.value.token.reveal";
    const CLEAR: &str = "arrow.settings.value.token.clear";
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    assert_eq!(token(&rig), Some(SecretState::Empty));
    for button in [REVEAL, CLEAR] {
        assert_eq!(rig.window.debug_bounds(button), None, "{button}");
    }
    type_in(&mut rig, "arrow.settings.value.token", "hunter2");
    assert_eq!(token(&rig), Some(SecretState::Typed));
    press(rig.window, REVEAL);
    save(&mut rig).await;
    assert_eq!(token(&rig), Some(SecretState::Saved));
    assert_eq!(saved(&rig, "TOKEN"), None);
    press(rig.window, CLEAR);
    save(&mut rig).await;
    assert_eq!(token(&rig), Some(SecretState::Empty));
}

#[gpui::test]
async fn what_was_typed_is_still_there_when_the_dialog_opens_again(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    type_in(&mut rig, "arrow.settings.value.token", "hunter2");
    press(rig.window, "arrow.settings.value.token.reveal");
    press(rig.window, CLOSE);
    assert!(!is_open(&rig));
    turn_to(&mut rig, SettingsSection::Variables).await;
    assert!(is_changed(&rig));
    let variables = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    variables.read_with(rig.window, |variables, cx| {
        let typed = |name: &str| variables.texts[name].state.read(cx).value();
        assert_eq!(
            (typed("NAME").as_ref(), typed("TOKEN").as_ref()),
            ("Arena", "hunter2")
        );
        assert!(variables.texts["TOKEN"].is_masked);
    });
    assert_eq!(saved(&rig, "NAME"), None);
}

async fn typed_and_then_shown_as_nightly(
    asked: &str,
    follow: fn(&ArrowStore),
    cx: &mut TestAppContext,
) -> bool {
    let mut rig = shown_by_name(asked, &ALONE, cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    rig.app.read_with(rig.window, |model, _| {
        follow(&model.services.arrows);
        keep(model, &[(NIGHTLY, None)]);
    });
    wait_for(&rig.arrow, rig.window, |arrow| {
        let detail = arrow.detail();
        detail.is_some_and(|detail| detail.namespace == NIGHTLY)
    })
    .await;
    rig.window.run_until_parked();
    is_changed(&rig)
}

#[gpui::test]
async fn a_draft_goes_along_with_a_switch(cx: &mut TestAppContext) {
    let switched = |arrows: &ArrowStore| arrows.follow_replacement(GAME, NIGHTLY);
    assert!(typed_and_then_shown_as_nightly(GAME, switched, cx).await);
}

#[gpui::test]
async fn a_draft_stays_behind_when_another_version_is_shown(cx: &mut TestAppContext) {
    const ANY_VERSION: &str = "github.com/acme/game";
    assert!(!typed_and_then_shown_as_nightly(ANY_VERSION, |_| {}, cx).await);
}

#[gpui::test]
async fn a_typed_secret_goes_when_the_next_version_says_it_is_none(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    let ordinary = json!({"name": "TOKEN", "description": "", "type": "string"});
    declare(&rig.core, NIGHTLY, json!({"variables": [ordinary]}));
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.token", "hunter2");
    assert!(is_changed(&rig));
    rig.app.read_with(rig.window, |model, _| {
        model.services.arrows.follow_replacement(GAME, NIGHTLY);
        keep(model, &[(NIGHTLY, None)]);
    });
    wait_for(&rig.arrow, rig.window, |arrow| {
        let detail = arrow.detail();
        detail.is_some_and(|detail| detail.variables.len() == 1)
    })
    .await;
    rig.window.run_until_parked();
    assert!(!is_changed(&rig));
    let variables = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    let shown = variables.read_with(rig.window, |variables, cx| {
        variables.texts["TOKEN"].state.read(cx).value()
    });
    assert_eq!(shown.as_ref(), "");
}

#[gpui::test]
async fn tab_leaves_a_field_of_one_line(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    let variables = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    let typed = |rig: &mut Rig<'_>| {
        rig.window.update(|window, cx| {
            let state = variables.read(cx).texts["NAME"].state.read(cx);
            (state.focus_handle(cx).is_focused(window), state.value())
        })
    };
    assert_eq!(typed(&mut rig), (true, "Arena".into()));
    rig.window.simulate_keystrokes("tab");
    assert_eq!(typed(&mut rig), (false, "Arena".into()));
    assert!(is_open(&rig));
}

async fn show_variables(
    rig: &Rig<'_>,
    variables: Value,
) {
    let mut cx = rig.window.clone();
    let count = variables.as_array().unwrap().len();
    declare(&rig.core, GAME, json!({"variables": variables}));
    let key = arrow_detail_key(GAME);
    rig.app
        .read_with(&cx, |model, _| model.services.queries.invalidate(&key));
    wait_for(&rig.arrow, &mut cx, |arrow| {
        arrow.detail().unwrap().variables.len() == count
    })
    .await;
}

#[gpui::test]
async fn what_is_left_of_a_save_is_refused_once_the_arrow_was_switched(cx: &mut TestAppContext) {
    let secrets = MemorySecrets::default();
    let file = Arc::new(MemorySettingsFile::default());
    let settings = SavedSettings::new(file, Arc::new(secrets.clone()));
    let mut rig = shown_saving(settings.clone(), &ALONE, json!({}), cx).await;
    let token = json!({"name": "TOKEN", "description": "", "type": "string", "sensitive": true});
    let name = json!({"name": "NAME", "description": "", "type": "string"});
    show_variables(&rig, json!([token, name])).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.token", "hunter2");
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    secrets.before_next_use(move || settings.move_to(HOST, GAME, NIGHTLY).unwrap());
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, APPLY);
    let variables = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    wait_for(&variables, rig.window, |variables| !variables.is_saving).await;
    let title = "Couldn't save NAME for game";
    is_told_alone(&rig.app, &alert, title, LEFT, rig.window).await;
    assert_eq!(saved(&rig, "NAME"), None);
}

#[gpui::test]
async fn a_refusal_whose_row_went_with_the_old_version_is_told(cx: &mut TestAppContext) {
    let secrets = MemorySecrets::default();
    let file = Arc::new(MemorySettingsFile::default());
    let settings = SavedSettings::new(file, Arc::new(secrets.clone()));
    let mut rig = shown_saving(settings.clone(), &ALONE, json!({}), cx).await;
    let token = json!({"name": "TOKEN", "description": "", "type": "string", "sensitive": true});
    let name = json!({"name": "NAME", "description": "", "type": "string"});
    show_variables(&rig, json!([token, name])).await;
    declare(&rig.core, NIGHTLY, json!({"variables": [token]}));
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.token", "hunter2");
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    let (go, wait_go) = std::sync::mpsc::channel::<()>();
    let (ask, asked) = std::sync::mpsc::channel();
    secrets.before_next_use(move || {
        ask.send(()).unwrap();
        wait_go.recv().unwrap();
    });
    press(rig.window, APPLY);
    asked.recv().unwrap();
    settings.move_to(HOST, GAME, NIGHTLY).unwrap();
    rig.app.read_with(rig.window, |model, _| {
        model.services.arrows.follow_replacement(GAME, NIGHTLY);
        keep(model, &[(NIGHTLY, None)]);
    });
    wait_for(&rig.arrow, rig.window, |arrow| {
        arrow.detail().unwrap().variables.len() == 1
    })
    .await;
    rig.window.run_until_parked();
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    go.send(()).unwrap();
    let title = "Couldn't save NAME for game";
    is_told_alone(&rig.app, &alert, title, LEFT, rig.window).await;
}

#[derive(Default)]
struct FullDisk(MemorySettingsFile);

impl SettingsFile for FullDisk {
    fn hosts(&self) -> Result<Vec<String>, String> {
        self.0.hosts()
    }

    fn read(
        &self,
        host: &str,
    ) -> Result<Option<Value>, String> {
        self.0.read(host)
    }

    fn write(
        &self,
        _: &str,
        _: Value,
    ) -> Result<(), String> {
        Err("the disk is full".into())
    }

    fn remove(
        &self,
        host: &str,
    ) -> Result<(), String> {
        self.0.remove(host)
    }

    fn keep_spare(
        &self,
        host: &str,
    ) -> Result<(), String> {
        self.0.keep_spare(host)
    }

    fn set_aside(
        &self,
        host: &str,
    ) -> Result<String, String> {
        self.0.set_aside(host)
    }

    fn kept_copies(&self) -> Result<Vec<String>, String> {
        self.0.kept_copies()
    }

    fn was_unreadable(&self) -> bool {
        self.0.was_unreadable()
    }
}

#[gpui::test]
async fn a_save_that_fails_once_the_dialog_is_closed_is_told(cx: &mut TestAppContext) {
    let saved = SavedSettings::new(
        Arc::new(FullDisk::default()),
        Arc::new(MemorySecrets::default()),
    );
    let mut rig = shown_saving(saved, &ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    let variables = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    rig.window.update(|_, cx| {
        variables.update(cx, |variables, cx| variables.save(cx));
        close(&rig.app, cx);
    });
    let title = "Couldn't save NAME for game";
    let reason = "The disk is full.";
    is_told_alone(&rig.app, &alert, title, reason, rig.window).await;
}
