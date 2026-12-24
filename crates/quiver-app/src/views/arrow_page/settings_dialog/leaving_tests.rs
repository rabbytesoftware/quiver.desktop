use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_state::domain::ArrowState;
use serde_json::json;

use super::testing::{is_open, turn_to, ALONE};
use super::*;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::arrow_page::testing::{follow, path_of, shown, Rig};
use crate::views::removal::REMOVAL_MODAL;
use crate::views::starting::testing::{press, wait_for, GAME};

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
    for rows in [&ALONE[..], &WITH_MAPS] {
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
        rig.core
            .route_error(Method::Get, &path_of(GAME), 404, "no such arrow");
        let library = rig.core.wait_stream("/v0/arrow", 0).await;
        library.send_json(json!({"event": "removed", "namespace": GAME}));
        wait_for(&rig.arrow, rig.window, |arrow| arrow.detail().is_none()).await;
        assert_eq!((is_open(&rig), asks(&rig)), (false, (false, false)));
    }
}
