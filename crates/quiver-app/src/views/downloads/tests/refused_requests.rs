use quiver_state::downloads::JobButton;

use super::*;
use crate::views::refused::testing::Refusals;

const PAUSE: &str = "/v0/download/caddy/pause";
const RESUME: &str = "/v0/download/caddy/resume";
const CANCEL: &str = "/v0/download/caddy";
const MOVE: &str = "/v0/download/minecraft/move";
const EVERY: &str = "/v0/download";
const REASON: &str = "Its steps have started.";

#[gpui::test]
async fn each_request_that_is_refused_is_told_with_what_was_asked(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let handle = app.clone();
    for (button, method, path, title) in [
        (JobButton::Pause, Method::Post, PAUSE, "Couldn't pause"),
        (JobButton::Resume, Method::Post, RESUME, "Couldn't resume"),
        (JobButton::Cancel, Method::Delete, CANCEL, "Couldn't cancel"),
    ] {
        core.route_error(method, path, 422, "its steps have started");
        handle.update(refusals.window, |app, cx| {
            press_job(app, "caddy".into(), button, cx);
        });
        let title = format!("{title} caddy");
        refusals.is_told_alone(&title, REASON).await;
    }
    core.route_error(Method::Post, MOVE, 422, "its steps have started");
    handle.update(refusals.window, |app, cx| {
        press_job(app, "minecraft".into(), JobButton::DownloadNow, cx);
    });
    let title = "Couldn't download minecraft now";
    refusals.is_told_alone(title, REASON).await;
}

#[gpui::test]
async fn a_card_that_may_not_move_and_a_list_that_is_not_cleared_are_told(cx: &mut TestAppContext) {
    let (app, core) = with_downloads(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let (view, window) = open(cx, app.clone());
    core.route_error(Method::Post, MOVE, 422, "its steps have started");
    view.update(window, |view, cx| {
        view.move_job("minecraft".into(), DropTarget::Now, cx);
    });
    let title = "Couldn't move minecraft";
    refusals.is_told_alone(title, REASON).await;
    core.route_error(Method::Delete, EVERY, 422, "its steps have started");
    click(window, "downloads.clear");
    let title = "Couldn't clear the finished downloads";
    refusals.is_told_alone(title, REASON).await;
}
