use quiver_state::downloads::JobButton;

use super::*;
use crate::views::refused::testing::Refusals;

const REASON: &str = "Its steps have started.";

#[gpui::test]
async fn each_request_that_is_refused_is_told_with_what_was_asked(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let handle = app.clone();
    for (button, method, title) in [
        (JobButton::Pause, Method::Patch, "Couldn't pause"),
        (JobButton::Resume, Method::Patch, "Couldn't resume"),
        (JobButton::Cancel, Method::Delete, "Couldn't cancel"),
    ] {
        core.route_error(method, CADDY, 422, "its steps have started");
        handle.update(refusals.window, |app, cx| {
            press_job(app, "caddy".into(), button, cx);
        });
        let title = format!("{title} caddy");
        refusals.is_told_alone(&title, REASON).await;
    }
    core.route_error(Method::Patch, MINECRAFT, 422, "its steps have started");
    handle.update(refusals.window, |app, cx| {
        press_job(app, "minecraft".into(), JobButton::DownloadNow, cx);
    });
    let title = "Couldn't download minecraft now";
    refusals.is_told_alone(title, REASON).await;
}

#[gpui::test]
async fn a_card_that_may_not_move_is_told(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let (view, window) = open(cx, app.clone());
    core.route_error(Method::Patch, MINECRAFT, 422, "its steps have started");
    view.update(window, |view, cx| {
        view.move_job("minecraft".into(), DropTarget::Now, cx);
    });
    let title = "Couldn't move minecraft";
    refusals.is_told_alone(title, REASON).await;
}
