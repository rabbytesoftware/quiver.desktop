use std::collections::BTreeMap;

use gpui::TestAppContext;
use quiver_state::arrow_details::variable_form::SecretState;
use quiver_state::core_api::Method;
use quiver_state::domain::ConsentPermission;
use quiver_ui::install_menu;
use serde_json::json;

use super::*;
use crate::views::arrow_page::testing::{path_of, serve, shown, Rig};
use crate::views::starting::testing::{press, wait_for, PicksTheLast, GAME, UNINSTALL_GAME};

const HOST: &str = "local";
const ACCEPTED: u16 = 202;
const MAPS: &str = "github.com/acme/maps@stable";
const UNINSTALL_MAPS: &str = "/v0/runtime/github.com%2Facme%2Fmaps%40stable/uninstall";
const SWITCH_GAME: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable/switch";
const UPDATE_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/update";
const ALONE: [(&str, Option<&str>); 1] = [(GAME, None)];
const WITH_MAPS: [(&str, Option<&str>); 2] = [(GAME, None), (MAPS, Some(GAME))];

const APPLY: &str = "arrow.settings.apply";
const CANCEL: &str = "arrow.settings.cancel";
const UNINSTALL: &str = "arrow.settings.uninstall";
const ROW_OF_MAPS: &str = "arrow.settings.uninstall.github.com/acme/maps@stable";

fn turn_to(
    rig: &mut Rig<'_>,
    section: SettingsSection,
) {
    rig.window.update(|_, cx| open(&rig.arrow, section, cx));
    rig.window.run_until_parked();
}

fn is_open(rig: &Rig<'_>) -> bool {
    rig.app
        .read_with(rig.window, |model, _| model.modals.is_open(SETTINGS))
}

fn dialog_of(rig: &Rig<'_>) -> Entity<SettingsDialog> {
    rig.app.read_with(rig.window, |model, _| {
        let shown = model.modals.views().last().cloned();
        shown.unwrap().downcast::<SettingsDialog>().unwrap()
    })
}

fn is_changed(rig: &Rig<'_>) -> bool {
    dialog_of(rig).read_with(rig.window, |dialog, cx| dialog.is_changed(dialog.asked, cx))
}

fn token(rig: &Rig<'_>) -> Option<SecretState> {
    let variables = dialog_of(rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    variables.read_with(rig.window, |variables, _| {
        let fields = variables.draft.fields();
        let token = fields.iter().find(|field| field.variable.name == "TOKEN");
        token.and_then(|field| field.secret)
    })
}

fn type_in(
    rig: &mut Rig<'_>,
    field: &'static str,
    text: &str,
) {
    press(rig.window, field);
    rig.window.simulate_input(text);
    rig.window.run_until_parked();
}

fn saved(
    rig: &Rig<'_>,
    name: &str,
) -> Option<String> {
    rig.app.read_with(rig.window, |model, _| {
        let saved = model.services.saved.of(HOST, GAME);
        saved.values.get(name).cloned()
    })
}

async fn save(rig: &mut Rig<'_>) {
    press(rig.window, APPLY);
    let variables = dialog_of(rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    wait_for(&variables, rig.window, |variables| !variables.is_saving).await;
    variables.read_with(rig.window, |variables, _| {
        assert_eq!(variables.refused, BTreeMap::new());
        assert!(!variables.is_changed());
    });
    rig.window.run_until_parked();
}

#[gpui::test]
async fn every_section_opens_with_a_press(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Dependencies);
    for (section, row, inside) in [
        (
            SettingsSection::Variables,
            "arrow.settings.variables",
            "arrow.settings.value.name",
        ),
        (
            SettingsSection::Version,
            "arrow.settings.version",
            "arrow.settings.version.channel",
        ),
        (
            SettingsSection::Extensions,
            "arrow.settings.extensions",
            ROW_OF_MAPS,
        ),
        (
            SettingsSection::General,
            "arrow.settings.general",
            UNINSTALL,
        ),
    ] {
        assert_eq!(rig.window.debug_bounds(inside), None, "{row}");
        press(rig.window, row);
        assert!(rig.window.debug_bounds(inside).is_some(), "{row}");
        let asked = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.asked);
        assert_eq!(asked, section);
    }
    press(rig.window, "arrow.settings.dependencies");
    let asked = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.asked);
    assert_eq!(asked, SettingsSection::Dependencies);
}

#[gpui::test]
async fn what_is_typed_is_saved_with_save_only(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables);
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
    turn_to(&mut rig, SettingsSection::Variables);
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
    turn_to(&mut rig, SettingsSection::Variables);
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
    turn_to(&mut rig, SettingsSection::Variables);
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
async fn uninstall_closes_the_dialog_and_is_sent(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General);
    press(rig.window, UNINSTALL);
    assert!(!is_open(&rig));
    rig.core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn an_installed_arrow_can_leave_the_library_from_the_dialog(cx: &mut TestAppContext) {
    const REMOVE: &str = "arrow.settings.remove";
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General);
    press(rig.window, REMOVE);
    assert!(!is_open(&rig));
    rig.core.wait_call(Method::Delete, &path_of(GAME)).await;
}

#[gpui::test]
async fn what_was_allowed_is_asked_again(cx: &mut TestAppContext) {
    const ASK_AGAIN: &str = "arrow.settings.ask-again";
    let mut rig = shown(&ALONE, json!({}), cx).await;
    let saved = rig
        .app
        .read_with(rig.window, |model, _| model.services.saved.clone());
    let permission = ConsentPermission {
        kind: "internet".into(),
        arrow: GAME.into(),
        ports: vec!["GAME_PORT".into()],
    };
    saved.allow(HOST, GAME, "execute", &[permission]).unwrap();
    turn_to(&mut rig, SettingsSection::General);
    press(rig.window, ASK_AGAIN);
    assert!(!saved.has_allowed(HOST, GAME));
}

#[gpui::test]
async fn another_version_is_followed_with_switch_only(cx: &mut TestAppContext) {
    const CHANNEL: &str = "arrow.settings.version.channel";
    let mut rig = shown(&ALONE, json!({}), cx).await;
    rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
    turn_to(&mut rig, SettingsSection::Version);
    for picker in ["arrow.settings.version.version", CHANNEL] {
        press(rig.window, picker);
        assert!(is_changed(&rig), "{picker}");
        press(rig.window, CANCEL);
        assert!(!is_changed(&rig), "{picker}");
    }
    press(rig.window, CHANNEL);
    press(rig.window, APPLY);
    assert!(!is_open(&rig));
    rig.core.wait_call(Method::Post, SWITCH_GAME).await;
}

#[gpui::test]
async fn an_update_is_started_from_the_version_section(cx: &mut TestAppContext) {
    let newer = json!({
        "available": {"ref": "v3", "commit": ""}, "outdated": true, "state": "outdated"
    });
    let mut rig = shown(&ALONE, newer, cx).await;
    turn_to(&mut rig, SettingsSection::Version);
    press(rig.window, "arrow.settings.update");
    assert!(!is_open(&rig));
    rig.core.wait_call(Method::Post, UPDATE_GAME).await;
}

#[gpui::test]
async fn an_extension_is_uninstalled_from_its_row(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    serve(&rig.core, MAPS, json!({}));
    rig.core
        .route_status(Method::Post, UNINSTALL_MAPS, ACCEPTED, None);
    turn_to(&mut rig, SettingsSection::Extensions);
    press(rig.window, ROW_OF_MAPS);
    rig.core.wait_call(Method::Post, UNINSTALL_MAPS).await;
    assert!(is_open(&rig));
}

#[gpui::test]
async fn it_closes_when_another_host_is_shown(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General);
    assert!(is_open(&rig));
    rig.app
        .read_with(rig.window, |model, _| model.services.host.enter("studio"));
    wait_for(&rig.app, rig.window, |model| {
        !model.modals.is_open(SETTINGS)
    })
    .await;
}

#[gpui::test]
async fn the_cross_on_the_art_closes_it(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General);
    assert!(is_open(&rig));
    press(rig.window, CLOSE);
    assert!(!is_open(&rig));
}
