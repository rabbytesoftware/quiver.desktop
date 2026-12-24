mod answers;
mod asked;
mod asked_from;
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
pub use asked_from::AskedFrom;

pub fn run(
    app: &Entity<AppModel>,
    namespace: &str,
    kind: ArrowActionKind,
    cx: &mut App,
) {
    let remove = |removal, cx: &mut App| {
        let from = AskedFrom::page_of(app.read(cx));
        removing::remove(app, namespace, removal, from, cx);
    };
    let action = match kind {
        ArrowActionKind::Uninstall => return remove(Removal::Uninstall, cx),
        ArrowActionKind::RemoveFromLibrary => return remove(Removal::RemoveFromLibrary, cx),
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

pub fn uninstall_from(
    app: &Entity<AppModel>,
    namespace: &str,
    from: AskedFrom,
    cx: &mut App,
) {
    removing::remove(app, namespace, Removal::Uninstall, from, cx);
}

pub fn start(
    app: &Entity<AppModel>,
    request: StartRequest,
    cx: &mut App,
) {
    let from = AskedFrom::page_of(app.read(cx));
    start_from(app, request, from, cx);
}

pub fn start_from(
    app: &Entity<AppModel>,
    request: StartRequest,
    from: AskedFrom,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        let entry = model.services.arrows.entry(&request.namespace);
        model.hosting.start_asked(&request, entry.as_ref());
        cx.notify();
        let (starts, handle) = (model.services.starts.clone(), model.handle().clone());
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
    let (app, from) = (cx.entity(), asked.from.clone());
    let on_yes = Rc::new(move |allowed, cx: &mut App| {
        start_from(&app, allowed, from.clone(), cx);
    });
    answered(model, asked, answer, on_yes, cx);
}

#[cfg(test)]
mod tests;
