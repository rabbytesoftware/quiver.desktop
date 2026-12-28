mod adding;
mod answers;
mod asked;
mod asked_from;
mod going_on;
mod refusing;
mod removal_asked;
mod removing;
#[cfg(test)]
pub(crate) mod testing;

use std::rc::Rc;

use gpui::{App, Context, Entity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};

use self::refusing::{is_without_core, refuse_without_core, title_of, with_its_name};
use crate::bridge::spawn_action;
use crate::model::AppModel;

pub use adding::add_to_library;
pub use answers::answered;
pub use asked::Asked;
pub use asked_from::AskedFrom;
pub use going_on::go_on;
pub use removal_asked::RemovalAsked;
pub use removing::{ask_and_remove, remove_from};

pub fn act(
    app: &Entity<AppModel>,
    namespace: &str,
    action: Action,
    cx: &mut App,
) {
    let host = app.read(cx).services.host.id();
    start(app, StartRequest::new(&host, namespace, action), cx);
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
        let request = with_its_name(request, model);
        if is_without_core(model) {
            return refuse_without_core(model, title_of(&request, model), cx);
        }
        model.landings.forget(&request.host, &request.namespace);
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
