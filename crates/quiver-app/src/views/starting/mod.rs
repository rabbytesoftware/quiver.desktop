mod answers;
mod asked;
mod removing;
#[cfg(test)]
pub(crate) mod testing;

use std::rc::Rc;

use gpui::{App, Context, Entity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::ArrowActionKind;

use crate::bridge::spawn_action;
use crate::model::AppModel;

pub use answers::answered;
pub use asked::Asked;

pub fn run(
    app: &Entity<AppModel>,
    namespace: &str,
    kind: ArrowActionKind,
    cx: &mut App,
) {
    let action = match kind {
        ArrowActionKind::Uninstall => {
            return removing::remove(app, namespace, Removal::Uninstall, cx)
        }
        ArrowActionKind::RemoveFromLibrary => {
            return removing::remove(app, namespace, Removal::RemoveFromLibrary, cx)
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

pub fn start(
    app: &Entity<AppModel>,
    request: StartRequest,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        let entry = model.services.arrows.entry(&request.namespace);
        model.hosting.start_asked(&request, entry.as_ref());
        cx.notify();
        let (starts, handle) = (model.services.starts.clone(), model.handle().clone());
        let from = model.route().clone();
        let sent = request.clone();
        let work = async move { starts.start(&sent).await };
        spawn_action(cx, &handle, work, move |model, answer, cx| {
            finish(model, Asked { request, from }, answer, cx);
        });
    });
}

pub fn finish(
    model: &mut AppModel,
    asked: Asked,
    answer: quiver_state::Result<StartAnswer>,
    cx: &mut Context<AppModel>,
) {
    model.hosting.start_answered(&asked.request, &answer);
    cx.notify();
    let app = cx.entity();
    let on_yes = Rc::new(move |allowed, cx: &mut App| start(&app, allowed, cx));
    answered(model, asked, answer, on_yes, cx);
}

#[cfg(test)]
mod tests;
