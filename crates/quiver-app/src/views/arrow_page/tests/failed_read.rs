use gpui::TestAppContext;
use quiver_state::arrow_details::reading::ReadFailure;
use quiver_state::core_api::Method;
use quiver_state::domain::ConnectionStatus;
use serde_json::json;

use super::route;
use crate::model::Route;
use crate::views::arrow_page::testing::{page_of, path_of, serve, PageRig};
use crate::views::starting::testing::{core_app, press, wait_for, GAME};

async fn failed(
    status: u16,
    cx: &mut TestAppContext,
) -> PageRig<'_> {
    let (app, core) = core_app(cx).await;
    core.route_error(Method::Get, &path_of(GAME), status, "not today");
    app.update(cx, |model, _| {
        model.demo = false;
        let status = ConnectionStatus::Ready;
        model.services.status.set_status(status);
    });
    let rig = page_of(app, core, GAME, cx);
    wait_for(&rig.arrow(), rig.window, |arrow| arrow.failure().is_some()).await;
    rig.window.run_until_parked();
    rig
}

#[gpui::test]
async fn an_arrow_nobody_knows_leads_to_discover(cx: &mut TestAppContext) {
    let rig = failed(404, cx).await;
    press(rig.window, "arrow.missing.discover");
    assert_eq!(route(&rig), Route::Home);
}

#[gpui::test]
async fn a_refused_read_can_be_tried_again(cx: &mut TestAppContext) {
    let rig = failed(500, cx).await;
    let failure = rig
        .arrow()
        .read_with(rig.window, |arrow, _| arrow.failure());
    assert_eq!(failure, Some(ReadFailure::Refused));
    serve(&rig.core, GAME, json!({}));
    press(rig.window, "arrow.error.retry");
    wait_for(&rig.arrow(), rig.window, |arrow| arrow.page().is_some()).await;
}
