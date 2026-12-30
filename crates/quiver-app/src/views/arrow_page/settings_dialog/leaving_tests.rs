use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_state::domain::ArrowState;
use quiver_state::queries::keys::arrow_detail_key;
use quiver_state::store::ArrowStore;
use serde_json::json;

use super::testing::{
    becomes, dialog_of, is_changed, is_open, save, saved, turn_to, type_in, ALONE,
};
use super::*;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::arrow_page::testing::{declare, follow, path_of, serve, shown, Rig};
use crate::views::refused::testing::is_told_alone;
use crate::views::removal::REMOVAL_MODAL;
use crate::views::starting::testing::{keep, press, wait_for, GAME};

const LIBRARY: &str = "/v0/arrow?user_installed=true";
const REMOVE: &str = "arrow.settings.remove";
const MAPS: &str = "github.com/acme/maps@stable";
const WITH_MAPS: [(&str, Option<&str>); 2] = [(GAME, None), (MAPS, Some(GAME))];

#[gpui::test]
async fn an_arrow_that_leaves_elsewhere_takes_settings_and_its_question_along(
    cx: &mut TestAppContext
) {
    let absent = json!({"state": "absent", "installed_at": null});
    let listed = [
        json!({
            "namespace": "github.com/acme/game", "name": "Listed",
            "versions": [{"ref": "stable", "resolved_ref": "v2", "state": "absent"}]
        }),
        json!({
            "namespace": "github.com/acme/maps", "name": "Listed",
            "extends": "github.com/acme/game", "extension_type": "maps", "parent": GAME,
            "versions": [{"ref": "stable", "resolved_ref": "v1", "state": "ready"}]
        }),
    ];
    let preview = json!({"state": "absent", "installed_at": null, "user_installed": false});
    let cases = [(&ALONE[..], true), (&WITH_MAPS, true), (&ALONE, false)];
    for (rows, has_preview) in cases {
        let mut rig = shown(rows, absent.clone(), cx).await;
        rig.core
            .route(Method::Get, LIBRARY, json!(listed[..rows.len()]));
        let _listeners = follow(&rig.app, &rig.core, rig.window).await;
        wait_for(&rig.app, rig.window, |model| {
            let state = |arrow| model.services.arrows.live_state(arrow);
            let is_listed = state(GAME) == Some(ArrowState::Absent);
            is_listed && (rows.len() == 1 || state(MAPS) == Some(ArrowState::Ready))
        })
        .await;
        turn_to(&mut rig, SettingsSection::General).await;
        let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
        press(rig.window, REMOVE);
        rig.window.run_until_parked();
        if let Some(button) = rig.window.debug_bounds(REMOVE).filter(|_| rows.len() == 1) {
            rig.window
                .simulate_click(button.center(), gpui::Modifiers::none());
        }
        let asks = |rig: &Rig<'_>| {
            let has_dialog = |model: &AppModel, _: &App| model.modals.is_open(REMOVAL_MODAL);
            (
                alert.question().is_some(),
                rig.app.read_with(rig.window, has_dialog),
            )
        };
        let has_extensions = rows.len() > 1;
        assert_eq!(asks(&rig), (!has_extensions, has_extensions));
        match has_preview {
            true => serve(&rig.core, GAME, preview.clone()),
            false => rig
                .core
                .route_error(Method::Get, &path_of(GAME), 404, "no such arrow"),
        }
        let library = rig.core.wait_stream("/v0/arrow", 0).await;
        library.send_json(json!({"event": "removed", "namespace": GAME}));
        wait_for(&rig.arrow, rig.window, |arrow| {
            let detail = arrow.detail();
            let is_preview = detail.is_some_and(|detail| !detail.user_installed);
            is_preview == has_preview && detail.is_some() == has_preview
        })
        .await;
        assert_eq!((is_open(&rig), asks(&rig)), (false, (false, false)));
    }
}

#[gpui::test]
async fn settings_closed_by_hand_take_their_question_along(cx: &mut TestAppContext) {
    let absent = json!({"state": "absent", "installed_at": null});
    for rows in [&ALONE[..], &WITH_MAPS] {
        let mut rig = shown(rows, absent.clone(), cx).await;
        becomes(&rig, ArrowState::Absent);
        turn_to(&mut rig, SettingsSection::General).await;
        let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
        let is_asked = |rig: &Rig<'_>| {
            let has_dialog = |model: &AppModel, _: &App| model.modals.is_open(REMOVAL_MODAL);
            alert.question().is_some() || rig.app.read_with(rig.window, has_dialog)
        };
        press(rig.window, REMOVE);
        assert!(is_asked(&rig));
        rig.window.update(|_, cx| close(&rig.app, cx));
        rig.window.run_until_parked();
        assert_eq!((is_open(&rig), is_asked(&rig)), (false, false));
        assert_eq!(rig.core.calls_to(Method::Delete, &path_of(GAME)), 0);
    }
}

fn library_of(rig: &Rig<'_>) -> ArrowStore {
    rig.app
        .read_with(rig.window, |model, _| model.services.arrows.clone())
}

#[gpui::test]
async fn nothing_is_saved_for_an_arrow_that_left(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    let alert = rig.window.update(|_, cx| AlertInHand::install(cx));
    let preview = json!({"state": "absent", "installed_at": null, "user_installed": false});
    serve(&rig.core, GAME, preview);
    let variables = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.variables.clone());
    let library = library_of(&rig);
    variables.update(rig.window, |variables, cx| {
        library.set_catalog(&[]);
        variables.save(cx);
    });
    wait_for(&variables, rig.window, |variables| !variables.is_saving).await;
    let reason = "The arrow was removed or switched to another version.";
    let title = "Couldn't save NAME for game";
    is_told_alone(&rig.app, &alert, title, reason, rig.window).await;
    assert_eq!(saved(&rig, "NAME"), None);
}

#[gpui::test]
async fn settings_without_a_section_close(cx: &mut TestAppContext) {
    let browsed = json!({"state": "absent", "installed_at": null, "user_installed": false});
    let mut rig = shown(&[], browsed, cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    assert!(is_open(&rig));
    let nothing = json!({"variables": [], "targets": {}});
    declare(&rig.core, GAME, nothing);
    rig.core.route(
        Method::Get,
        &format!("{}/dependencies", path_of(GAME)),
        json!({"dependencies": []}),
    );
    let key = arrow_detail_key(GAME);
    rig.app.read_with(rig.window, |model, _| {
        model.services.queries.invalidate(&key)
    });
    wait_for(&rig.app, rig.window, |model| {
        !model.modals.is_open(SETTINGS)
    })
    .await;
}

#[gpui::test]
async fn a_browsed_arrow_keeps_its_settings_while_the_library_is_read_again(
    cx: &mut TestAppContext
) {
    let browsed = json!({"state": "absent", "installed_at": null, "user_installed": false});
    let mut rig = shown(&[], browsed, cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    let library = library_of(&rig);
    library.reset();
    rig.window.run_until_parked();
    library.set_catalog(&[]);
    rig.window.run_until_parked();
    assert_eq!((is_open(&rig), is_changed(&rig)), (true, true));
}

#[gpui::test]
async fn what_was_typed_goes_with_the_arrow_also_when_settings_are_closed(cx: &mut TestAppContext) {
    let mut rig = shown(&ALONE, json!({"state": "absent"}), cx).await;
    turn_to(&mut rig, SettingsSection::Variables).await;
    type_in(&mut rig, "arrow.settings.value.name", "Arena");
    let dialog = dialog_of(&rig);
    let app = rig.app.clone();
    rig.window.update(|_, cx| close(&app, cx));
    for rows in [&[][..], &ALONE] {
        rig.app.read_with(rig.window, |model, _| keep(model, rows));
        rig.window.run_until_parked();
    }
    let is_changed = dialog.read_with(rig.window, |dialog, cx| {
        dialog.variables.read(cx).is_changed()
    });
    assert!(!is_changed);
}

#[gpui::test]
async fn a_dependency_keeps_its_settings_when_the_library_is_read_without_it(
    cx: &mut TestAppContext
) {
    for (state, live) in [
        ("ready", Some(ArrowState::Ready)),
        ("installing", Some(ArrowState::Installing)),
        ("ready", None),
    ] {
        let mut rig = shown(&ALONE, json!({"user_installed": false, "state": state}), cx).await;
        rig.core.route(Method::Get, LIBRARY, json!([]));
        turn_to(&mut rig, SettingsSection::Variables).await;
        type_in(&mut rig, "arrow.settings.value.name", "Arena");
        let _listeners = follow(&rig.app, &rig.core, rig.window).await;
        let library = rig.core.wait_stream("/v0/arrow", 0).await;
        let has_a_row = |model: &AppModel| model.services.arrows.entry(GAME).is_some();
        let installed = json!({
            "event": "upserted", "namespace": GAME, "name": "Game", "version": "v1"
        });
        wait_for(&rig.app, rig.window, |model| !has_a_row(model)).await;
        library.send_json(installed);
        if live.is_some() {
            let runtime = rig.core.wait_stream("/v0/runtime", 0).await;
            runtime.send_json(json!({"namespace": GAME, "state": state}));
        }
        wait_for(&rig.app, rig.window, |model| {
            has_a_row(model) && model.services.arrows.live_state(GAME) == live
        })
        .await;
        library.send_json(json!({"reconnected": true}));
        wait_for(&rig.app, rig.window, |model| !has_a_row(model)).await;
        assert_eq!((is_open(&rig), is_changed(&rig)), (true, true));
        save(&mut rig).await;
        assert_eq!(saved(&rig, "NAME").as_deref(), Some("Arena"));
    }
}
