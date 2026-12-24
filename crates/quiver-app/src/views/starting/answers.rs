use gpui::Context;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};
use quiver_state::namespace::bare_namespace;

use crate::model::{AppModel, Route};
use crate::views::consent;

pub(super) fn open_page(
    model: &mut AppModel,
    namespace: &str,
    cx: &mut Context<AppModel>,
) {
    let route = Route::Arrow {
        namespace: bare_namespace(namespace).to_owned(),
    };
    model.navigate(route, cx);
}

pub fn answered(
    model: &mut AppModel,
    request: StartRequest,
    answer: StartAnswer,
    cx: &mut Context<AppModel>,
) {
    match answer {
        StartAnswer::Sent | StartAnswer::UpToDate => {}
        StartAnswer::AskConsent(question) => consent::open(model, request, question, cx),
        StartAnswer::OpenParent(parent) => open_page(model, &parent, cx),
        StartAnswer::OtherPlatform(_)
        | StartAnswer::FixValues(_)
        | StartAnswer::ReleaseFailed(_) => open_page(model, &request.namespace, cx),
    }
}
