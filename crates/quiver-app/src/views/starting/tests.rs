use gpui::TestAppContext;
use quiver_state::arrow_app::ArrowWindowsState;
use quiver_state::core_api::Method;

use super::testing::{core_app, wait_for, GAME, START_GAME, STOP_GAME};
use super::*;
use crate::views::consent::CONSENT_MODAL;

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
async fn a_stop_is_sent_and_is_no_start_of_a_window(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx);
    cx.update(|cx| run(&app, GAME, ArrowActionKind::Stop, cx));
    app.read_with(cx, |model, _| {
        assert_eq!(model.hosting, ArrowWindowsState::default());
    });
    core.wait_call(Method::Post, STOP_GAME).await;
}
