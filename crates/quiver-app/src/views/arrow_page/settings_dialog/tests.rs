use std::collections::BTreeMap;
use std::sync::Arc;

use gpui::TestAppContext;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::core_api::Method;
use quiver_state::domain::{ArrowState, ConsentPermission, RuntimeUpdate};
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::listeners::Listeners;
use quiver_state::saved_settings::{MemorySecrets, MemorySettingsFile, SavedArrow, SavedSettings};
use quiver_ui::{install_menu, AlertAnswer, AlertRequest, AlertRole};
use serde_json::json;

use super::testing::{
    becomes, dialog_of, is_changed, is_open, save, turn_to, type_in, ALONE, APPLY, CANCEL, HOST,
};
use super::*;
use crate::model::{ArrowDialog, Route};
use crate::views::alert_in_hand::AlertInHand;
use crate::views::arrow_page::testing::{
    declare, follow, path_of, serve, shown, shown_saving, Rig,
};
use crate::views::refused::testing::{is_asked_or_told, is_told_alone};
use crate::views::removal::{CONFIRM, REMOVAL_MODAL};
use crate::views::starting::testing::{
    press, press_key, wait_for, PicksTheLast, GAME, UNINSTALL_GAME,
};

const LIBRARY: &str = "/v0/arrow?user_installed=true";
const ACCEPTED: u16 = 202;
const MAPS: &str = "github.com/acme/maps@stable";
const UNINSTALL_MAPS: &str = "/v0/runtime/github.com%2Facme%2Fmaps%40stable/uninstall";
const SWITCH_GAME: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable/switch";
const UPDATE_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/update";
const WITH_MAPS: [(&str, Option<&str>); 2] = [(GAME, None), (MAPS, Some(GAME))];

const UNINSTALL: &str = "arrow.settings.uninstall";
const REMOVE: &str = "arrow.settings.remove";
const ROW_OF_MAPS: &str = "arrow.settings.uninstall.github.com/acme/maps@stable";

#[gpui::test]
async fn every_section_is_reached_with_the_keyboard(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
    rig.window.simulate_keystrokes("tab");
    for section in SettingsSection::ALL {
        rig.window.simulate_keystrokes("tab");
        press_key(rig.window, "enter");
        let shown = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.asked);
        assert_eq!(shown, section);
    }
    assert!(is_open(&rig));
}

#[gpui::test]
async fn every_section_opens_with_a_press(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Dependencies).await;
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
async fn uninstall_closes_the_dialog_and_is_sent(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
    press(rig.window, UNINSTALL);
    assert!(!is_open(&rig));
    rig.core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn the_buttons_of_what_is_being_removed_are_gone_until_it_ends(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
    let dialog = dialog_of(&rig);
    let arrows = rig
        .app
        .read_with(rig.window, |model, _| model.services.arrows.clone());
    let offers = |dialog: &SettingsDialog| {
        let line = &dialog.model.extensions[0];
        (
            !dialog.model.management.is_empty(),
            line.uninstall.is_some(),
        )
    };
    for (arrow, left) in [(GAME, (false, true)), (MAPS, (true, false))] {
        let number = arrows.begin_removal(arrow, Removal::Uninstall).unwrap();
        wait_for(&dialog, rig.window, |dialog| offers(dialog) == left).await;
        arrows.removal_refused(number);
        wait_for(&dialog, rig.window, |dialog| offers(dialog) == (true, true)).await;
    }
}

fn is_asked(rig: &Rig<'_>) -> bool {
    rig.app
        .read_with(rig.window, |model, _| model.modals.is_open(REMOVAL_MODAL))
}

#[gpui::test]
async fn the_size_goes_with_the_files(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
    let dialog = dialog_of(&rig);
    let sizes = |rig: &Rig<'_>| {
        dialog.read_with(rig.window, |dialog, _| {
            let info = dialog.model.info.iter().map(|line| line.label);
            let sizes = info.filter(|label| [keys::SIZE, keys::FILES].contains(label));
            sizes.collect::<Vec<_>>()
        })
    };
    assert_eq!(sizes(&rig), [keys::SIZE, keys::FILES]);
    for state in [ArrowState::Absent, ArrowState::Ready] {
        becomes(&rig, state);
        rig.window.run_until_parked();
        assert_eq!(sizes(&rig), [], "{state:?}");
    }
}

#[gpui::test]
async fn cancel_on_the_question_leads_back_to_the_dialog(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
    for (answer, stays) in [("removal.cancel", true), (CONFIRM, false)] {
        press(rig.window, UNINSTALL);
        assert!(is_asked(&rig), "{answer}");
        press(rig.window, answer);
        assert_eq!((is_open(&rig), is_asked(&rig)), (stays, false), "{answer}");
    }
    rig.core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn an_arrow_that_is_not_installed_leaves_the_library_from_the_dialog(
    cx: &mut TestAppContext
) {
    let absent = json!({"state": "absent", "installed_at": null});
    let mut rig = shown(&ALONE, absent, cx).await;
    becomes(&rig, ArrowState::Absent);
    turn_to(&mut rig, SettingsSection::General).await;
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, REMOVE);
    alert.answer(AlertAnswer::Cancel, rig.window);
    assert!(is_open(&rig));
    press(rig.window, REMOVE);
    assert!(is_open(&rig));
    assert_eq!(rig.core.calls_to(Method::Delete, &path_of(GAME)), 0);
    alert.answer(AlertAnswer::Go, rig.window);
    assert!(!is_open(&rig));
    rig.core.wait_call(Method::Delete, &path_of(GAME)).await;
}

#[gpui::test]
async fn an_arrow_that_cannot_be_uninstalled_can_be_removed(cx: &mut TestAppContext) {
    let stuck = json!({"last_return": {"method": "_uninstall", "outcome": "failed"}});
    let mut rig = shown(&ALONE, stuck, cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
    assert!(rig.window.debug_bounds(UNINSTALL).is_some());
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, REMOVE);
    alert.answer(AlertAnswer::Go, rig.window);
    rig.core.wait_call(Method::Delete, &path_of(GAME)).await;
}

async fn with_a_secret<'a>(
    state: &str,
    secrets: &MemorySecrets,
    cx: &'a mut TestAppContext,
) -> (Rig<'a>, Listeners) {
    let file = Arc::new(MemorySettingsFile::default());
    let saved = SavedSettings::new(file, Arc::new(secrets.clone()));
    let installed_at = (state == "ready").then_some("2026-12-17T10:00:00Z");
    let extra = json!({"state": state, "installed_at": installed_at});
    let mut rig = shown_saving(saved, &ALONE, extra, cx).await;
    let version = json!({"ref": "stable", "resolved_ref": "v2", "state": state});
    let row = json!({
        "namespace": "github.com/acme/game", "name": "Game", "description": "", "tags": null,
        "versions": [version]
    });
    rig.core.route(Method::Get, LIBRARY, json!([row]));
    let listeners = follow(&rig.app, &rig.core, rig.window).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.token", "hunter2");
    save(&mut rig).await;
    let kept: Vec<String> = secrets.all().into_values().collect();
    assert_eq!(kept, ["hunter2"]);
    turn_to(&mut rig, SettingsSection::General).await;
    (rig, listeners)
}

fn settings_of(rig: &Rig<'_>) -> SavedSettings {
    rig.app
        .read_with(rig.window, |model, _| model.services.saved.clone())
}

#[gpui::test]
async fn remove_from_library_empties_the_keychain(cx: &mut TestAppContext) {
    let secrets = MemorySecrets::default();
    let (rig, _listeners) = with_a_secret("absent", &secrets, cx).await;
    rig.core
        .route_status(Method::Delete, &path_of(GAME), 204, None);
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, REMOVE);
    alert.answer(AlertAnswer::Go, rig.window);
    rig.core.wait_call(Method::Delete, &path_of(GAME)).await;
    let library = rig.core.wait_stream("/v0/arrow", 0).await;
    let saved = settings_of(&rig);
    let mut changes = saved.store().subscribe();
    library.send_json(json!({"event": "removed", "namespace": GAME}));
    while saved.of(HOST, GAME) != SavedArrow::default() {
        changes.changed().await.unwrap();
    }
    saved.clean_up_every_host().await.unwrap();
    assert_eq!(secrets.all(), BTreeMap::new());
}

#[gpui::test]
async fn uninstall_keeps_the_values_and_the_keychain(cx: &mut TestAppContext) {
    let secrets = MemorySecrets::default();
    let (rig, _listeners) = with_a_secret("ready", &secrets, cx).await;
    let saved = settings_of(&rig);
    let (before, kept) = (saved.of(HOST, GAME), secrets.all());
    press(rig.window, UNINSTALL);
    rig.core.wait_call(Method::Post, UNINSTALL_GAME).await;
    let runs = rig.core.wait_stream("/v0/runtime", 0).await;
    let arrows = rig
        .app
        .read_with(rig.window, |model, _| model.services.arrows.clone());
    let mut changes = arrows.store().subscribe();
    runs.send_json(json!({
        "namespace": GAME, "state": "absent", "active_run": null,
        "last_return": {"method": "_uninstall", "outcome": "success"}
    }));
    while arrows
        .entry(GAME)
        .is_none_or(|entry| entry.state != ArrowState::Absent)
    {
        changes.changed().await.unwrap();
    }
    saved.clean_up_every_host().await.unwrap();
    assert_eq!((saved.of(HOST, GAME), secrets.all()), (before, kept));
}

#[gpui::test]
async fn an_arrow_installed_behind_the_open_dialog_is_not_removed(cx: &mut TestAppContext) {
    let absent = json!({"state": "absent", "installed_at": null});
    let mut rig = shown(&ALONE, absent, cx).await;
    becomes(&rig, ArrowState::Absent);
    turn_to(&mut rig, SettingsSection::General).await;
    serve(&rig.core, GAME, json!({}));
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, REMOVE);
    alert.answer(AlertAnswer::Go, rig.window);
    let title = "Couldn't remove game from your library";
    let reason = "It is installed or being installed.";
    is_told_alone(&rig.app, &alert, title, reason, rig.window).await;
    assert_eq!(rig.core.calls_to(Method::Delete, &path_of(GAME)), 0);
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
    turn_to(&mut rig, SettingsSection::General).await;
    let mut changes = saved.store().subscribe();
    press(rig.window, ASK_AGAIN);
    while saved.has_allowed(HOST, GAME) {
        changes.changed().await.unwrap();
    }
}

#[gpui::test]
async fn another_version_is_followed_with_switch_only(cx: &mut TestAppContext) {
    const CHANNEL: &str = "arrow.settings.version.channel";
    let mut rig = shown(&ALONE, json!({}), cx).await;
    rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
    turn_to(&mut rig, SettingsSection::Version).await;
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

async fn start_the_update(
    state: &str,
    cx: &mut TestAppContext,
) {
    let newer = json!({
        "available": {"ref": "v3", "commit": ""}, "outdated": true, "state": state
    });
    let mut rig = shown(&ALONE, newer, cx).await;
    turn_to(&mut rig, SettingsSection::Version).await;
    press(rig.window, "arrow.settings.update");
    assert!(!is_open(&rig));
    rig.core.wait_call(Method::Post, UPDATE_GAME).await;
}

#[gpui::test]
async fn an_update_is_started_from_the_version_section(cx: &mut TestAppContext) {
    start_the_update("outdated", cx).await;
}

#[gpui::test]
async fn a_running_arrow_is_updated_from_the_version_section(cx: &mut TestAppContext) {
    start_the_update("running", cx).await;
}

#[gpui::test]
async fn an_extension_is_uninstalled_from_its_row(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    serve(&rig.core, MAPS, json!({}));
    rig.core
        .route_status(Method::Post, UNINSTALL_MAPS, ACCEPTED, None);
    turn_to(&mut rig, SettingsSection::Extensions).await;
    press(rig.window, ROW_OF_MAPS);
    rig.core.wait_call(Method::Post, UNINSTALL_MAPS).await;
    assert!(is_open(&rig));
}

#[gpui::test]
async fn it_closes_when_another_host_is_shown(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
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
    turn_to(&mut rig, SettingsSection::General).await;
    assert!(is_open(&rig));
    press(rig.window, CLOSE);
    assert!(!is_open(&rig));
}

#[gpui::test]
async fn a_refusal_is_told_over_the_dialog_which_stays_open(cx: &mut TestAppContext) {
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    serve(&rig.core, MAPS, json!({}));
    rig.core
        .route_error(Method::Post, UNINSTALL_MAPS, 422, "another arrow needs it");
    turn_to(&mut rig, SettingsSection::Extensions).await;
    let before = rig
        .app
        .read_with(rig.window, |model, _| model.route().clone());
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, ROW_OF_MAPS);
    let (title, reason) = ("Couldn't uninstall maps", "Another arrow needs it.");
    is_told_alone(&rig.app, &alert, title, reason, rig.window).await;
    assert!(is_open(&rig));
    let read = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.model.clone());
    assert_eq!(read.extensions[0].notice, None);
    let now = rig
        .app
        .read_with(rig.window, |model, _| model.route().clone());
    assert_eq!(now, before);
}

#[gpui::test]
async fn an_extension_another_arrow_needs_is_not_uninstalled_from_its_row(cx: &mut TestAppContext) {
    const NEEDS_MAPS: &str = "github.com/acme/atlas@stable";
    let rows = [(GAME, None), (MAPS, Some(GAME)), (NEEDS_MAPS, None)];
    let mut rig = shown(&rows, json!({}), cx).await;
    serve(&rig.core, MAPS, json!({}));
    let dependents = format!("{}/dependents", path_of(MAPS));
    let needed = json!({"dependents": [NEEDS_MAPS]});
    rig.core.route(Method::Get, &dependents, needed);
    turn_to(&mut rig, SettingsSection::Extensions).await;
    wait_for(&dialog_of(&rig), rig.window, |dialog| {
        let uninstall = dialog.model.extensions[0].uninstall;
        uninstall.is_some_and(|uninstall| !uninstall.is_possible())
    })
    .await;
    rig.window.run_until_parked();
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    press(rig.window, ROW_OF_MAPS);
    rig.window.run_until_parked();
    assert_eq!(rig.core.calls_to(Method::Post, UNINSTALL_MAPS), 0);
    assert_eq!(alert.notice(), None);
}

#[gpui::test]
async fn an_extension_with_a_wrong_value_leads_to_its_variables(cx: &mut TestAppContext) {
    let slots = json!({
        "name": "SLOTS", "description": "", "type": "number", "max": 10, "default": "80"
    });
    let mut rig = shown(&WITH_MAPS, json!({}), cx).await;
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    rig.app.read_with(rig.window, |model, _| {
        let update = RuntimeUpdate {
            namespace: MAPS.into(),
            state: ArrowState::Absent,
            ..RuntimeUpdate::default()
        };
        model.services.arrows.apply_runtime_update(update);
    });
    let absent = json!({"state": "absent", "user_installed": false});
    serve(&rig.core, MAPS, absent);
    declare(&rig.core, MAPS, json!({"variables": [slots]}));
    turn_to(&mut rig, SettingsSection::Extensions).await;
    press(
        rig.window,
        "arrow.settings.install.github.com/acme/maps@stable",
    );
    is_asked_or_told(&rig.app, &alert, rig.window).await;
    let asked = AlertRequest {
        title: "Couldn't install maps".into(),
        message: "SLOTS: At most 10.".into(),
        cancel: "Cancel".into(),
        go: "Configure".into(),
        role: AlertRole::Accept,
    };
    assert_eq!(alert.question(), Some(asked));
    assert!(is_open(&rig));
    alert.answer(AlertAnswer::Go, rig.window);
    assert!(!is_open(&rig));
    rig.app.update(rig.window, |model, _| {
        assert_eq!(model.route(), &Route::arrow(MAPS));
        assert_eq!(model.take_dialog(MAPS), Some(ArrowDialog::Variables));
    });
}

#[gpui::test]
async fn uninstall_keeps_its_place_when_the_size_is_read(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::General).await;
    let dialog = dialog_of(&rig);
    let mut place_with = |usage| {
        dialog.update(rig.window, |dialog, cx| {
            dialog.usage = usage;
            dialog.read_again(cx);
        });
        rig.window.run_until_parked();
        rig.window.debug_bounds(UNINSTALL)
    };
    let usage = Usage {
        bytes: 1_500_000,
        files: 12,
        measured_at: String::new(),
    };
    let before = place_with(None);
    assert!(before.is_some());
    assert_eq!(place_with(Some(usage)), before);
}
