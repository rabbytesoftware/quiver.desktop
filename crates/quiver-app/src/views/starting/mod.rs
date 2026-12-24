mod answers;
mod removing;
#[cfg(test)]
pub(crate) mod testing;

use gpui::{App, Entity};
use quiver_state::arrow_details::banner::{Action, EXECUTE};
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};
use quiver_state::arrow_details::ArrowActionKind;

use crate::bridge::spawn_action;
use crate::model::AppModel;

pub use answers::answered;

pub fn run(
    app: &Entity<AppModel>,
    namespace: &str,
    kind: ArrowActionKind,
    cx: &mut App,
) {
    let action = match kind {
        ArrowActionKind::Uninstall => return removing::uninstall(app, namespace, cx),
        ArrowActionKind::RemoveFromLibrary => {
            return removing::remove_from_library(app, namespace, cx)
        }
        ArrowActionKind::AddToLibrary => Action::AddToLibrary,
        ArrowActionKind::Install => Action::Install,
        ArrowActionKind::Reinstall => Action::Reinstall,
        ArrowActionKind::Update => Action::Update,
        ArrowActionKind::Execute => Action::Start,
        ArrowActionKind::Stop => Action::Stop,
        ArrowActionKind::Restart => Action::Restart,
    };
    let host = app.read(cx).services.host.id();
    start(app, StartRequest::new(&host, namespace, action), cx);
}

fn opens_a_window(request: &StartRequest) -> bool {
    request.action.method() == Some(EXECUTE)
}

pub fn start(
    app: &Entity<AppModel>,
    request: StartRequest,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        if opens_a_window(&request) {
            model.hosting.started_here(&request.namespace);
        }
        let (starts, handle) = (model.services.starts.clone(), model.handle().clone());
        let sent = request.clone();
        let work = async move { starts.start(&sent).await };
        spawn_action(cx, &handle, work, move |model, answer, cx| {
            finish(model, request, answer, cx);
        });
    });
}

fn finish(
    model: &mut AppModel,
    request: StartRequest,
    answer: quiver_state::Result<StartAnswer>,
    cx: &mut gpui::Context<AppModel>,
) {
    let was_sent = matches!(answer, Ok(StartAnswer::Sent | StartAnswer::UnderWay));
    if opens_a_window(&request) && !was_sent {
        model.hosting.start_failed(&request.namespace);
    }
    match answer {
        Ok(answer) => answered(model, request, answer, cx),
        Err(err) => log::warn!(
            "{:?} on {} failed: {err}",
            request.action,
            request.namespace
        ),
    }
}

#[cfg(test)]
mod tests;
