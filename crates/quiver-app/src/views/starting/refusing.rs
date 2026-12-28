use gpui::Context;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::tries::{Tried, TryFailure};
use quiver_state::domain::{ConnectionKind, ConnectionStatus};
use quiver_state::namespace::name_in;
use quiver_state::refused::{RefusedPress, TriedArrow};

use crate::model::AppModel;

fn other_host(model: &AppModel) -> Option<String> {
    let connections = model.services.connections.snapshot();
    let active = connections.active()?;
    (active.kind == ConnectionKind::Remote).then(|| active.name.clone())
}

fn name_of(
    request: &StartRequest,
    model: &AppModel,
) -> String {
    let known = model.services.arrows.name_of(&request.namespace);
    let known = Some(known).filter(|name| !name.is_empty());
    let named = request.name.clone().or(known);
    named.unwrap_or_else(|| name_in(&request.namespace).to_owned())
}

pub(super) fn with_its_name(
    request: StartRequest,
    model: &AppModel,
) -> StartRequest {
    let name = name_of(&request, model);
    request.named(&name)
}

pub(super) fn title_of(
    request: &StartRequest,
    model: &AppModel,
) -> String {
    let tried = Tried::Action(request.action.clone());
    tried.failed_line(&name_of(request, model), &model.translator)
}

pub(super) fn refuse_without_core(
    model: &mut AppModel,
    title: impl FnOnce(&AppModel) -> String,
    cx: &mut Context<AppModel>,
) -> bool {
    if model.services.status.status() != ConnectionStatus::Disconnected {
        return false;
    }
    let press = RefusedPress::without_core(title(model), &model.translator);
    model.refuse(press, cx);
    true
}

pub(super) fn refuse_start(
    model: &mut AppModel,
    request: &StartRequest,
    failure: &TryFailure,
    cx: &mut Context<AppModel>,
) {
    log::warn!("{}: {}", request.namespace, failure.kind());
    let press = RefusedPress::of_start(
        request,
        failure,
        &TriedArrow {
            namespace: &request.namespace,
            name: &name_of(request, model),
            other_host: other_host(model).as_deref(),
            entries: &model.services.arrows.entries(),
        },
        &model.translator,
    );
    model.refuse(press, cx);
}

pub(super) fn refuse_removal(
    model: &mut AppModel,
    tried: &Tried,
    (namespace, name): (&str, &str),
    failure: &TryFailure,
    cx: &mut Context<AppModel>,
) {
    log::warn!("{namespace}: {}", failure.kind());
    let arrow = TriedArrow {
        namespace,
        name,
        other_host: None,
        entries: &model.services.arrows.entries(),
    };
    let press = RefusedPress::of_try(tried, failure, &arrow, &model.translator);
    model.refuse(press, cx);
}
