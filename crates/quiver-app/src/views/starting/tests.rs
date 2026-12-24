use gpui::TestAppContext;
use quiver_state::arrow_app::ArrowWindowsState;
use quiver_state::core_api::Method;

use super::testing::{core_app, press, wait_for, ModalsOf, GAME, START_GAME, STOP_GAME};
use super::*;
use crate::views::consent::{CONFIRM, CONSENT_MODAL};

#[gpui::test]
async fn a_start_that_needs_consent_asks_and_sends_nothing(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    cx.update(|cx| run(&app, GAME, ArrowActionKind::Execute, cx));
    wait_for(&app, cx, |model| model.modals.is_open(CONSENT_MODAL)).await;
    assert_eq!(core.calls_to(Method::Post, START_GAME), 0);
    app.read_with(cx, |model, _| {
        assert_eq!(model.hosting, ArrowWindowsState::default());
    });
}

#[gpui::test]
async fn an_allowed_start_is_sent_and_waits_for_its_window(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    cx.update(|cx| run(&app, GAME, ArrowActionKind::Execute, cx));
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
    let (app, core) = core_app(cx);
    cx.update(|cx| run(&app, GAME, ArrowActionKind::Stop, cx));
    app.read_with(cx, |model, _| {
        assert_eq!(model.hosting, ArrowWindowsState::default());
    });
    core.wait_call(Method::Post, STOP_GAME).await;
}
