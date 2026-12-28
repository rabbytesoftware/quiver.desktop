use gpui::{Empty, TestAppContext, VisualTestContext};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_ui::{
    tell_in_alert, AlertAnswer, AlertNotice, AlertRequest, AlertRole, AlertSight, ToastKind,
};
use serde_json::json;

use super::*;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::starting::testing::{
    core_app, is_not_installed, keep, press, wait_for, ModalsOf, GAME, GAME_PATH, UNINSTALL_GAME,
};
use crate::views::starting::{remove_from, AskedFrom};

const MAPS: &str = "github.com/acme/maps@stable";
const WITH_MAPS: &[(&str, Option<&str>)] = &[(GAME, None), (MAPS, Some(GAME))];
const ALONE: &[(&str, Option<&str>)] = &[(GAME, None)];
const OTHER_HOST: &str = "studio";

struct Asking<'a> {
    app: Entity<AppModel>,
    core: FakeCoreApi,
    alert: AlertInHand,
    window: &'a mut VisualTestContext,
}

async fn asking<'a>(
    rows: &[(&str, Option<&str>)],
    removal: Removal,
    cx: &'a mut TestAppContext,
) -> Asking<'a> {
    let (app, core) = core_app(cx).await;
    let alert = cx.update(AlertInHand::install);
    app.update(cx, |model, _| keep(model, rows));
    let (_, asked) = cx.add_window_view(|_, _| Empty);
    asked.update(|window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        remove_from(&app, GAME, removal, from, window, cx);
    });
    let shown = app.clone();
    let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
    window.run_until_parked();
    Asking {
        app,
        core,
        alert,
        window,
    }
}

impl Asking<'_> {
    fn has_dialog(&self) -> bool {
        self.app
            .read_with(self.window, |model, _| model.modals.is_open(REMOVAL_MODAL))
    }

    fn go_to(
        &self,
        host: &str,
    ) {
        self.app
            .read_with(self.window, |model, _| model.services.host.enter(host));
    }
}

#[gpui::test]
async fn an_app_with_extensions_is_uninstalled_only_after_a_yes(cx: &mut TestAppContext) {
    let asked = asking(WITH_MAPS, Removal::Uninstall, cx).await;
    assert_eq!((asked.has_dialog(), asked.alert.question()), (true, None));
    assert_eq!(asked.core.calls(), []);
    press(asked.window, CONFIRM);
    assert!(!asked.has_dialog());
    asked.core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn an_app_with_extensions_leaves_the_library_only_after_a_yes(cx: &mut TestAppContext) {
    let asked = asking(WITH_MAPS, Removal::RemoveFromLibrary, cx).await;
    is_not_installed(&asked.core);
    assert_eq!((asked.has_dialog(), asked.alert.question()), (true, None));
    assert_eq!(asked.core.calls(), []);
    press(asked.window, CONFIRM);
    assert!(!asked.has_dialog());
    asked.core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
async fn cancel_uninstalls_nothing(cx: &mut TestAppContext) {
    let asked = asking(WITH_MAPS, Removal::Uninstall, cx).await;
    press(asked.window, CANCEL);
    assert!(!asked.has_dialog());
    assert_eq!(asked.core.calls(), []);
}

#[gpui::test]
async fn the_system_asks_before_an_arrow_leaves_the_library(cx: &mut TestAppContext) {
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx).await;
    is_not_installed(&asked.core);
    let question = AlertRequest {
        title: "Remove game?".into(),
        message: "Its files and saved settings will be deleted.".into(),
        cancel: "Cancel".into(),
        go: "Remove".into(),
        role: AlertRole::Destructive,
    };
    assert_eq!(asked.alert.question(), Some(question));
    assert!(!asked.has_dialog());
    assert_eq!(asked.core.calls(), []);
    asked.alert.answer(AlertAnswer::Go, asked.window);
    asked.core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
async fn without_a_yes_the_arrow_stays(cx: &mut TestAppContext) {
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx).await;
    asked.alert.answer(AlertAnswer::Cancel, asked.window);
    assert_eq!(asked.core.calls(), []);
}

#[gpui::test]
async fn a_yes_after_the_host_changed_removes_nothing_and_says_so(cx: &mut TestAppContext) {
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx).await;
    asked.go_to(OTHER_HOST);
    asked.alert.answer(AlertAnswer::Go, asked.window);
    asked.window.run_until_parked();
    assert_eq!(asked.core.calls(), []);
    let line = "Couldn't remove game from your library. Another host is in use.";
    asked.app.read_with(asked.window, |model, _| {
        assert_eq!(model.toast(), Some((ToastKind::Error, line.into())));
    });
}

impl Asking<'_> {
    fn is_asked(&self) -> bool {
        self.alert.question().is_some() || self.has_dialog()
    }

    fn list(
        &self,
        rows: &[(&str, Option<&str>)],
    ) {
        self.app
            .read_with(self.window, |model, _| keep(model, rows));
    }

    async fn until_nothing_is_asked(&self) {
        let window = &mut self.window.clone();
        let alert = self.alert.clone();
        wait_for(&self.app, window, |model| {
            alert.question().is_none() && !model.modals.is_open(REMOVAL_MODAL)
        })
        .await;
    }
}

#[gpui::test]
async fn the_question_goes_away_with_its_arrow_and_not_with_another(cx: &mut TestAppContext) {
    for rows in [ALONE, WITH_MAPS] {
        let asked = asking(rows, Removal::RemoveFromLibrary, cx).await;
        asked
            .core
            .route_error(Method::Get, GAME_PATH, 404, "no such arrow");
        asked.list(ALONE);
        asked.window.run_until_parked();
        assert!(asked.is_asked());
        asked.list(&[(MAPS, None)]);
        asked.until_nothing_is_asked().await;
        assert_eq!(asked.core.calls_to(Method::Delete, GAME_PATH), 0);
    }
}

#[gpui::test]
async fn a_question_asked_before_the_library_was_read_goes_away_as_well(cx: &mut TestAppContext) {
    let asked = asking(&[], Removal::RemoveFromLibrary, cx).await;
    asked
        .core
        .route_error(Method::Get, GAME_PATH, 404, "no such arrow");
    asked.list(ALONE);
    asked.window.run_until_parked();
    assert!(asked.is_asked());
    asked.list(&[]);
    asked.until_nothing_is_asked().await;
}

#[gpui::test]
async fn the_question_stays_while_core_says_the_arrow_is_installed(cx: &mut TestAppContext) {
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx).await;
    let detail = |state: &str| {
        json!({
            "namespace": GAME, "name": "Game", "state": state, "user_installed": false
        })
    };
    asked.core.route(Method::Get, GAME_PATH, detail("ready"));
    for (rows, asked_before) in [(&[][..], 0), (&[(MAPS, None)], 1)] {
        asked.list(rows);
        let core = asked.core.clone();
        wait_for(&asked.app, asked.window, |_| {
            core.calls_to(Method::Get, GAME_PATH) > asked_before
        })
        .await;
    }
    assert!(asked.is_asked());
    asked.core.route(Method::Get, GAME_PATH, detail("absent"));
    asked.list(&[]);
    asked.until_nothing_is_asked().await;
}

#[gpui::test]
async fn the_question_goes_away_with_the_host_it_was_asked_on(cx: &mut TestAppContext) {
    let asked = asking(WITH_MAPS, Removal::Uninstall, cx).await;
    asked.go_to(OTHER_HOST);
    wait_for(&asked.app, asked.window, |model| {
        !model.modals.is_open(REMOVAL_MODAL)
    })
    .await;
    assert_eq!(asked.core.calls(), []);
}

#[gpui::test]
async fn a_withdrawn_question_is_left_out_and_the_next_one_comes(cx: &mut TestAppContext) {
    const ATLAS: &str = "github.com/acme/atlas@stable";
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx).await;
    asked.list(&[(GAME, None), (MAPS, None), (ATLAS, None)]);
    let app = asked.app.clone();
    let waiting = asked.window.update(|window, cx| {
        [MAPS, ATLAS].map(|arrow| {
            let from = AskedFrom::page_of(app.read(cx));
            let removal = Removal::RemoveFromLibrary;
            remove_from(&app, arrow, removal, from, window, cx).unwrap()
        })
    });
    asked
        .window
        .update(|_, cx| waiting[0].withdraw(&asked.app, cx));
    asked
        .core
        .route_error(Method::Get, GAME_PATH, 404, "no such arrow");
    let title = |alert: &AlertInHand| alert.question().map(|question| question.title);
    assert_eq!(title(&asked.alert), Some("Remove game?".into()));
    asked.list(&[(MAPS, None), (ATLAS, None)]);
    let alert = asked.alert.clone();
    wait_for(&asked.app, asked.window, |_| {
        title(&alert) == Some("Remove atlas?".into())
    })
    .await;
    assert_eq!(waiting.map(|asked| asked.is_open()), [false, true]);
}

#[gpui::test]
async fn a_question_waits_for_the_alert_that_is_open(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let alert = cx.update(AlertInHand::install);
    app.update(cx, |model, _| keep(model, ALONE));
    let (_, window) = cx.add_window_view(|_, _| Empty);
    let refused = AlertNotice {
        title: "Couldn't start Atlas".into(),
        message: None,
        agree: "OK".into(),
    };
    let asked = window.update(|window, cx| {
        tell_in_alert(refused.clone(), |_, _, _| {}, window, cx);
        let from = AskedFrom::page_of(app.read(cx));
        remove_from(&app, GAME, Removal::RemoveFromLibrary, from, window, cx)
    });
    window.run_until_parked();
    assert_eq!((alert.notice(), alert.question()), (Some(refused), None));
    assert!(asked.is_some_and(|asked| asked.is_open()));
    alert.sight(AlertSight::Seen, window);
    let title = alert.question().map(|question| question.title);
    assert_eq!(title, Some("Remove game?".into()));
}
