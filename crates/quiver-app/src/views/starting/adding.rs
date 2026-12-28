use gpui::{App, Context, Entity};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};

use super::refusing::{is_without_core, refuse_without_core, title_of};
use super::{finish, Asked, AskedFrom};
use crate::bridge::spawn_action;
use crate::model::AppModel;

pub fn add_to_library(
    app: &Entity<AppModel>,
    host: &str,
    arrow: &str,
    name: &str,
    on_added: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) {
    let request = StartRequest::new(host, arrow, Action::AddToLibrary).named(name);
    app.update(cx, |model, cx| {
        if is_without_core(model) {
            return refuse_without_core(model, title_of(&request, model), cx);
        }
        model.landings.forget(host, arrow);
        let from = AskedFrom::page_of(model);
        let (starts, handle) = (model.services.starts.clone(), model.handle().clone());
        let sent = request.clone();
        let work = async move { starts.start(&sent).await };
        spawn_action(cx, &handle, work, move |model, answer, cx| {
            added(model, Asked { request, from }, answer, on_added, cx);
        });
    });
}

fn added(
    model: &mut AppModel,
    asked: Asked,
    answer: quiver_state::Result<StartAnswer>,
    on_added: impl FnOnce(&mut App) + 'static,
    cx: &mut Context<AppModel>,
) {
    let is_added = matches!(answer, Ok(StartAnswer::Sent));
    if is_added && model.services.host.id() == asked.request.host {
        return cx.defer(on_added);
    }
    finish(model, asked, answer, cx);
}
