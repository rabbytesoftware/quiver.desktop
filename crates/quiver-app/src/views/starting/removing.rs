use gpui::{App, Entity};
use quiver_state::extensions::{removal_question, RemovalAnswer};
use quiver_state::queries::mutations::Mutations;

use super::answers::open_page;
use crate::bridge::spawn_detached;
use crate::model::AppModel;

pub(super) fn uninstall(
    app: &Entity<AppModel>,
    namespace: &str,
    cx: &mut App,
) {
    app.update(cx, |model, cx| {
        let question = removal_question(&model.services.arrows.entries(), namespace);
        if !question.extensions.is_empty() {
            return open_page(model, namespace, cx);
        }
        let (starts, host) = (model.services.starts.clone(), model.services.host.id());
        let namespace = namespace.to_owned();
        spawn_detached(model.handle(), async move {
            log_removal(&namespace, starts.uninstall(&host, &namespace).await);
        });
    });
}

fn log_removal(
    namespace: &str,
    answer: quiver_state::Result<RemovalAnswer>,
) {
    match answer {
        Ok(RemovalAnswer::Started | RemovalAnswer::StillGoing) => {}
        Ok(RemovalAnswer::ExtensionStays { message, .. } | RemovalAnswer::Refused(message)) => {
            log::warn!("{namespace} stays installed: {message}")
        }
        Err(err) => log::warn!("uninstalling {namespace} failed: {err}"),
    }
}

pub(super) fn remove_from_library(
    app: &Entity<AppModel>,
    namespace: &str,
    cx: &mut App,
) {
    let model = app.read(cx);
    let services = &model.services;
    let mutations = Mutations::new(services.api.clone(), services.queries.clone());
    let namespace = namespace.to_owned();
    spawn_detached(model.handle(), async move {
        if let Err(err) = mutations.remove_arrow(&namespace).await {
            log::warn!("removing {namespace} from the library failed: {err}");
        }
    });
}
