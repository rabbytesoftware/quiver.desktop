use gpui::{TestAppContext, VisualTestContext};
use quiver_state::arrow_details::ArrowActionKind;
use quiver_state::core_api::{FakeCoreApi, Method};

use super::*;
use crate::views::starting;
use crate::views::starting::testing::{core_app, keep, press, ModalsOf, GAME, UNINSTALL_GAME};

const MAPS: &str = "github.com/acme/maps@stable";
const OTHER_HOST: &str = "studio";

const GAME_ROW: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";

fn asking(
    kind: ArrowActionKind,
    cx: &mut TestAppContext,
) -> (Entity<AppModel>, FakeCoreApi, &mut VisualTestContext) {
    let (app, core) = core_app(cx);
    app.update(cx, |model, _| {
        keep(model, &[(GAME, None), (MAPS, Some(GAME))])
    });
    cx.update(|cx| starting::run(&app, GAME, kind, cx));
    let shown = app.clone();
    let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
    window.run_until_parked();
    (app, core, window)
}

fn is_asking(
    app: &Entity<AppModel>,
    window: &VisualTestContext,
) -> bool {
    app.read_with(window, |model, _| model.modals.is_open(REMOVAL_MODAL))
}

#[gpui::test]
async fn an_app_with_extensions_is_uninstalled_only_after_a_yes(cx: &mut TestAppContext) {
    let (app, core, window) = asking(ArrowActionKind::Uninstall, cx);
    assert!(is_asking(&app, window));
    assert_eq!(core.calls(), []);
    press(window, CONFIRM);
    assert!(!is_asking(&app, window));
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
async fn an_app_with_extensions_leaves_the_library_only_after_a_yes(cx: &mut TestAppContext) {
    let (app, core, window) = asking(ArrowActionKind::RemoveFromLibrary, cx);
    assert!(is_asking(&app, window));
    assert_eq!(core.calls(), []);
    press(window, CONFIRM);
    assert!(!is_asking(&app, window));
    core.wait_call(Method::Delete, GAME_ROW).await;
}

#[gpui::test]
fn cancel_uninstalls_nothing(cx: &mut TestAppContext) {
    let (app, core, window) = asking(ArrowActionKind::Uninstall, cx);
    press(window, CANCEL);
    assert!(!is_asking(&app, window));
    assert_eq!(core.calls(), []);
}

#[gpui::test]
async fn the_question_goes_away_with_the_host_it_was_asked_on(cx: &mut TestAppContext) {
    let (app, core, window) = asking(ArrowActionKind::Uninstall, cx);
    app.read_with(window, |model, _| model.services.host.enter(OTHER_HOST));
    starting::testing::wait_for(&app, window, |model| !model.modals.is_open(REMOVAL_MODAL)).await;
    assert_eq!(core.calls(), []);
}
