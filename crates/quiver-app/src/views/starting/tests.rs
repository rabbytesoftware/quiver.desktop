use gpui::{Empty, TestAppContext, Window};
use quiver_state::arrow_app::ArrowWindowsState;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::core_api::Method;
use quiver_state::domain::ConnectionStatus;
use quiver_ui::ToastKind;

use super::testing::{core_app, press, wait_for, ModalsOf, GAME, START_GAME, STOP_GAME};
use super::*;
use crate::views::consent::{CONFIRM, CONSENT_MODAL};

#[gpui::test]
async fn a_start_that_needs_consent_asks_and_sends_nothing(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    cx.update(|cx| act(&app, GAME, Action::Start, cx));
    wait_for(&app, cx, |model| model.modals.is_open(CONSENT_MODAL)).await;
    assert_eq!(core.calls_to(Method::Post, START_GAME), 0);
    app.read_with(cx, |model, _| {
        assert_eq!(model.hosting, ArrowWindowsState::default());
    });
}

#[gpui::test]
async fn an_allowed_start_is_sent_and_waits_for_its_window(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    cx.update(|cx| act(&app, GAME, Action::Start, cx));
    wait_for(&app, cx, |model| model.modals.is_open(CONSENT_MODAL)).await;
    let shown = app.clone();
    let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
    window.run_until_parked();
    press(window, CONFIRM);
    core.wait_call(Method::Post, START_GAME).await;
    let mut waiting = ArrowWindowsState::default();
    waiting.start_asked(&StartRequest::new("local", GAME, Action::Start), None);
    app.read_with(window, |model, _| assert_eq!(model.hosting, waiting));
}

#[gpui::test]
async fn a_stop_is_sent_and_is_no_start_of_a_window(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    cx.update(|cx| act(&app, GAME, Action::Stop, cx));
    app.read_with(cx, |model, _| {
        assert_eq!(model.hosting, ArrowWindowsState::default());
    });
    core.wait_call(Method::Post, STOP_GAME).await;
}

async fn told_at_once_and_not_kept(
    press: impl FnOnce(&Entity<AppModel>, &mut Window, &mut App),
    cx: &mut TestAppContext,
) {
    let (app, _core) = core_app(cx).await;
    let (_, window) = cx.add_window_view(|_, _| Empty);
    let status = app.read_with(window, |model, _| model.services.status.clone());
    status.set_status(ConnectionStatus::Disconnected);
    window.update(|window, cx| press(&app, window, cx));
    app.read_with(window, |model, _| {
        let told = (ToastKind::Error, "Can’t reach quiver.core".into());
        assert_eq!(model.toast(), Some(told));
        assert_eq!(model.hosting, ArrowWindowsState::default());
        assert_eq!(model.modals.views().count(), 0);
    });
    status.set_status(ConnectionStatus::Ready);
    window.run_until_parked();
    app.read_with(window, |model, _| {
        assert_eq!(model.services.starts.tries().failed("local", GAME), None);
    });
}

#[gpui::test]
async fn a_start_while_core_is_away_is_told_and_not_kept(cx: &mut TestAppContext) {
    told_at_once_and_not_kept(|app, _, cx| act(app, GAME, Action::Start, cx), cx).await;
}

fn leaves(removal: Removal) -> impl FnOnce(&Entity<AppModel>, &mut Window, &mut App) {
    move |app, window, cx| {
        let from = AskedFrom::page_of(app.read(cx));
        remove_from(app, GAME, removal, from, window, cx);
    }
}

#[gpui::test]
async fn an_uninstall_while_core_is_away_is_told_and_not_kept(cx: &mut TestAppContext) {
    told_at_once_and_not_kept(leaves(Removal::Uninstall), cx).await;
}

#[gpui::test]
async fn a_removal_while_core_is_away_is_told_and_asks_nothing(cx: &mut TestAppContext) {
    told_at_once_and_not_kept(leaves(Removal::RemoveFromLibrary), cx).await;
}
