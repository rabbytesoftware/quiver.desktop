use gpui::{Empty, TestAppContext, VisualTestContext};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_ui::{AlertAnswer, AlertRequest, AlertRole, ToastKind};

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

fn asking<'a>(
    rows: &[(&str, Option<&str>)],
    removal: Removal,
    cx: &'a mut TestAppContext,
) -> Asking<'a> {
    let (app, core) = core_app(cx);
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
    let asked = asking(WITH_MAPS, Removal::Uninstall, cx);
    assert_eq!((asked.has_dialog(), asked.alert.question()), (true, None));
    assert_eq!(asked.core.calls(), []);
    press(asked.window, CONFIRM);
    assert!(!asked.has_dialog());
    asked.core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn an_app_with_extensions_leaves_the_library_only_after_a_yes(cx: &mut TestAppContext) {
    let asked = asking(WITH_MAPS, Removal::RemoveFromLibrary, cx);
    is_not_installed(&asked.core);
    assert_eq!((asked.has_dialog(), asked.alert.question()), (true, None));
    assert_eq!(asked.core.calls(), []);
    press(asked.window, CONFIRM);
    assert!(!asked.has_dialog());
    asked.core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
fn cancel_uninstalls_nothing(cx: &mut TestAppContext) {
    let asked = asking(WITH_MAPS, Removal::Uninstall, cx);
    press(asked.window, CANCEL);
    assert!(!asked.has_dialog());
    assert_eq!(asked.core.calls(), []);
}

#[gpui::test]
async fn the_system_asks_before_an_arrow_leaves_the_library(cx: &mut TestAppContext) {
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx);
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
fn without_a_yes_the_arrow_stays(cx: &mut TestAppContext) {
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx);
    asked.alert.answer(AlertAnswer::Cancel, asked.window);
    assert_eq!(asked.core.calls(), []);
}

#[gpui::test]
fn a_yes_after_the_host_changed_removes_nothing_and_says_so(cx: &mut TestAppContext) {
    let asked = asking(ALONE, Removal::RemoveFromLibrary, cx);
    asked.go_to(OTHER_HOST);
    asked.alert.answer(AlertAnswer::Go, asked.window);
    asked.window.run_until_parked();
    assert_eq!(asked.core.calls(), []);
    let line = "Couldn't remove game from your library: another host is in use";
    asked.app.read_with(asked.window, |model, _| {
        assert_eq!(model.toast(), Some((ToastKind::Error, line.into())));
    });
}

#[gpui::test]
fn the_question_goes_away_with_its_arrow_and_not_with_another(cx: &mut TestAppContext) {
    for rows in [ALONE, WITH_MAPS] {
        let asked = asking(rows, Removal::RemoveFromLibrary, cx);
        let is_asked = |asked: &Asking<'_>| asked.alert.question().is_some() || asked.has_dialog();
        for (left, stays) in [(&[(GAME, None)][..], true), (&[(MAPS, None)], false)] {
            asked
                .app
                .read_with(asked.window, |model, _| keep(model, left));
            asked.window.run_until_parked();
            assert_eq!(is_asked(&asked), stays);
        }
        assert_eq!(asked.core.calls(), []);
    }
}

#[gpui::test]
async fn the_question_goes_away_with_the_host_it_was_asked_on(cx: &mut TestAppContext) {
    let asked = asking(WITH_MAPS, Removal::Uninstall, cx);
    asked.go_to(OTHER_HOST);
    wait_for(&asked.app, asked.window, |model| {
        !model.modals.is_open(REMOVAL_MODAL)
    })
    .await;
    assert_eq!(asked.core.calls(), []);
}
