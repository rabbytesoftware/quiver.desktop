use gpui::Context;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};
use quiver_state::arrow_details::tries::TryFailure;
use quiver_state::Error;

use super::refusing::refuse_start;
use super::{Asked, AskedFrom};
use crate::model::AppModel;
use crate::views::consent::{self, OnYes};

fn failure_of(
    answer: &quiver_state::Result<StartAnswer>,
    request: &StartRequest,
    from: &AskedFrom,
    model: &AppModel,
) -> Option<TryFailure> {
    let is_elsewhere = model.services.host.id() != request.host;
    match answer {
        Ok(
            StartAnswer::AskConsent(_)
            | StartAnswer::OpenParent(_)
            | StartAnswer::FixValues(_)
            | StartAnswer::OtherPlatform(_),
        ) if is_elsewhere => Some(TryFailure::Failed(Error::HostChanged)),
        Ok(StartAnswer::OpenParent(parent)) if !from.is_page_in(model) => {
            Some(TryFailure::ParentMissing(parent.clone()))
        }
        answer => TryFailure::of_start(answer),
    }
}

pub fn answered(
    model: &mut AppModel,
    asked: Asked,
    answer: quiver_state::Result<StartAnswer>,
    on_yes: OnYes,
    cx: &mut Context<AppModel>,
) {
    let Asked { request, from } = asked;
    if let Some(failure) = failure_of(&answer, &request, &from, model) {
        return refuse_start(model, &request, &failure, cx);
    }
    match answer {
        Ok(StartAnswer::AskConsent(question)) => {
            consent::open(model, request, question, on_yes, cx)
        }
        Ok(StartAnswer::OpenParent(parent)) => model.open_arrow(&parent, None, cx),
        Ok(_) | Err(_) => {}
    }
}

#[cfg(test)]
mod tests;
