use gpui::{TestAppContext, VisualTestContext};
use quiver_state::arrow_details::ArrowActionKind;
use quiver_state::core_api::{FakeCoreApi, Method};

use super::*;
use crate::views::starting;
use crate::views::starting::testing::{
    core_app, is_not_installed, keep, press, ModalsOf, GAME, GAME_PATH, UNINSTALL_GAME,
};

const MAPS: &str = "github.com/acme/maps@stable";
const WITH_MAPS: &[(&str, Option<&str>)] = &[(GAME, None), (MAPS, Some(GAME))];
const OTHER_HOST: &str = "studio";

fn asking<'a>(
    rows: &[(&str, Option<&str>)],
    kind: ArrowActionKind,
    cx: &'a mut TestAppContext,
) -> (Entity<AppModel>, FakeCoreApi, &'a mut VisualTestContext) {
    let (app, core) = core_app(cx);
    app.update(cx, |model, _| keep(model, rows));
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
    let (app, core, window) = asking(WITH_MAPS, ArrowActionKind::Uninstall, cx);
    assert!(is_asking(&app, window));
    assert_eq!(core.calls(), []);
    press(window, CONFIRM);
    assert!(!is_asking(&app, window));
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

async fn leaves_only_after_a_yes(
    rows: &[(&str, Option<&str>)],
    cx: &mut TestAppContext,
) {
    let (app, core, window) = asking(rows, ArrowActionKind::RemoveFromLibrary, cx);
    is_not_installed(&core);
    assert!(is_asking(&app, window));
    assert_eq!(core.calls(), []);
    press(window, CONFIRM);
    assert!(!is_asking(&app, window));
    core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
async fn an_app_with_extensions_leaves_the_library_only_after_a_yes(cx: &mut TestAppContext) {
    leaves_only_after_a_yes(WITH_MAPS, cx).await;
}

#[gpui::test]
async fn an_arrow_without_extensions_leaves_the_library_only_after_a_yes(cx: &mut TestAppContext) {
    leaves_only_after_a_yes(&[(GAME, None)], cx).await;
}

#[gpui::test]
fn cancel_uninstalls_nothing(cx: &mut TestAppContext) {
    let (app, core, window) = asking(WITH_MAPS, ArrowActionKind::Uninstall, cx);
    press(window, CANCEL);
    assert!(!is_asking(&app, window));
    assert_eq!(core.calls(), []);
}

#[gpui::test]
async fn the_question_goes_away_with_the_host_it_was_asked_on(cx: &mut TestAppContext) {
    let (app, core, window) = asking(WITH_MAPS, ArrowActionKind::Uninstall, cx);
    app.read_with(window, |model, _| model.services.host.enter(OTHER_HOST));
    starting::testing::wait_for(&app, window, |model| !model.modals.is_open(REMOVAL_MODAL)).await;
    assert_eq!(core.calls(), []);
}
