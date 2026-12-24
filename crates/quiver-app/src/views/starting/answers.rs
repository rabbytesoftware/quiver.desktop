use gpui::Context;
use quiver_state::arrow_details::invoke::{StartAnswer, StartRequest};
use quiver_state::arrow_details::tries::TryFailure;
use quiver_state::namespace::bare_namespace;

use crate::model::{AppModel, Route};
use crate::views::consent::{self, OnYes};

pub(super) fn open_page(
    model: &mut AppModel,
    namespace: &str,
    cx: &mut Context<AppModel>,
) {
    model.navigate(Route::arrow(bare_namespace(namespace)), cx);
}

pub(super) fn show_failure(
    model: &mut AppModel,
    namespace: &str,
    failure: &TryFailure,
    cx: &mut Context<AppModel>,
) {
    log::warn!("{namespace}: {failure:?}");
    open_page(model, namespace, cx);
}

pub fn answered(
    model: &mut AppModel,
    request: StartRequest,
    answer: quiver_state::Result<StartAnswer>,
    on_yes: OnYes,
    cx: &mut Context<AppModel>,
) {
    if model.services.host.id() != request.host {
        return;
    }
    if let Some(failure) = TryFailure::of_start(&answer) {
        return show_failure(model, &request.namespace, &failure, cx);
    }
    match answer {
        Ok(StartAnswer::AskConsent(question)) => {
            consent::open(model, request, question, on_yes, cx)
        }
        Ok(StartAnswer::OpenParent(parent)) => open_page(model, &parent, cx),
        Ok(_) | Err(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::TestAppContext;
    use quiver_state::arrow_details::banner::Action;
    use quiver_state::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
    use quiver_state::consent::ConsentQuestion;
    use quiver_state::core_api::ApiError;
    use quiver_state::Error;

    use super::*;
    use crate::views::consent::CONSENT_MODAL;
    use crate::views::starting::testing::{core_app, GAME};

    const APP: &str = "github.com/char2cs/crowbar";

    fn question() -> StartAnswer {
        StartAnswer::AskConsent(ConsentQuestion {
            arrow: "Game".into(),
            action: Action::Start,
            groups: Vec::new(),
            permissions: Vec::new(),
        })
    }

    fn offline() -> StartAnswer {
        StartAnswer::ReleaseFailed(ReleaseFailure {
            kind: ReleaseResolveErrorKind::Offline,
            detail: String::new(),
        })
    }

    #[gpui::test]
    fn each_answer_leads_where_it_should(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx);
        let (home, game) = (Route::Home, Route::arrow("github.com/acme/game"));
        let refused = || Err(Error::Api(ApiError::new("a service cannot start", 422)));
        let other = StartAnswer::OtherPlatform("linux/amd64".into());
        let parent = StartAnswer::OpenParent(APP.into());
        for (host, answer, route, asks) in [
            ("local", Ok(StartAnswer::Sent), &home, false),
            ("local", Ok(StartAnswer::UnderWay), &home, false),
            ("local", Ok(StartAnswer::UpToDate), &home, false),
            ("local", Ok(question()), &home, true),
            ("local", Ok(parent), &Route::arrow(APP), false),
            ("local", Ok(other), &game, false),
            ("local", Ok(StartAnswer::FixValues(vec![])), &game, false),
            ("local", Ok(offline()), &game, false),
            ("local", refused(), &game, false),
            ("local", Err(Error::HostChanged), &home, false),
            ("another", Ok(question()), &home, false),
            ("another", refused(), &home, false),
        ] {
            let case = format!("{host} {answer:?}");
            app.update(cx, |model, cx| {
                model.navigate(Route::Home, cx);
                model.close_modal(CONSENT_MODAL, cx);
                let request = StartRequest::new(host, GAME, Action::Start);
                answered(model, request, answer, Rc::new(|_, _| {}), cx);
                let is_asking = model.modals.is_open(CONSENT_MODAL);
                assert_eq!((model.route(), is_asking), (route, asks), "{case}");
            });
        }
    }
}
