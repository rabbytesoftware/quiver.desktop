use gpui::{App, Entity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};

use super::{answers, finish, Asked, AskedFrom};
use crate::bridge::spawn_action;
use crate::model::AppModel;

pub fn add_to_library(
    app: &Entity<AppModel>,
    host: &str,
    arrow: &str,
    on_added: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) {
    let request = StartRequest::new(host, arrow, Action::AddToLibrary);
    app.update(cx, |model, cx| {
        if answers::tell_when_core_is_away(model, cx) {
            return;
        }
        let from = AskedFrom::page_of(model);
        let (starts, handle) = (model.services.starts.clone(), model.handle().clone());
        let sent = request.clone();
        let work = async move { starts.start(&sent).await };
        spawn_action(cx, &handle, work, move |model, answer, cx| {
            let is_added = matches!(answer, Ok(StartAnswer::Sent));
            if is_added && model.services.host.id() == request.host {
                return cx.defer(on_added);
            }
            finish(model, Asked { request, from }, answer, cx);
        });
    });
}
