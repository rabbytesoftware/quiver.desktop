use gpui::Context;
use quiver_state::arrow_details::invoke::StartAnswer;
use quiver_state::arrow_details::tries::{FailedTry, Tried, TryFailure};
use quiver_state::domain::ConnectionStatus;
use quiver_state::i18n::en::sidebar;
use quiver_ui::ToastKind;

use super::{Asked, AskedFrom};
use crate::model::AppModel;
use crate::views::consent::{self, OnYes};

pub(super) fn tell_when_core_is_away(
    model: &mut AppModel,
    cx: &mut Context<AppModel>,
) -> bool {
    let is_away = model.services.status.status() == ConnectionStatus::Disconnected;
    if is_away {
        model.show_toast(ToastKind::Error, model.t(sidebar::ARROWS_ERROR_TITLE), cx);
    }
    is_away
}

fn tell_failure(
    model: &mut AppModel,
    arrow: &str,
    tried: &Tried,
    cx: &mut Context<AppModel>,
) {
    let line = tried.failed_line(&model.services.arrows.name_of(arrow), &model.translator);
    model.show_toast(ToastKind::Error, line, cx);
}

pub(super) fn show_failure(
    model: &mut AppModel,
    from: &AskedFrom,
    failed: &FailedTry,
    cx: &mut Context<AppModel>,
) {
    log::warn!("{}: {}", failed.acts_on, failed.failure.kind());
    if from.is_shown_in(model) {
        return from.open(model, &failed.shown_on, cx);
    }
    tell_failure(model, &failed.acts_on, &failed.tried, cx);
}

pub fn answered(
    model: &mut AppModel,
    asked: Asked,
    answer: quiver_state::Result<StartAnswer>,
    on_yes: OnYes,
    cx: &mut Context<AppModel>,
) {
    let Asked { request, from } = asked;
    if model.services.host.id() != request.host {
        return;
    }
    let arrow = request.namespace.clone();
    let tried = Tried::Action(request.action.clone());
    if let Some(failure) = TryFailure::of_start(&answer) {
        let failed = FailedTry {
            shown_on: request.shown_on,
            acts_on: arrow,
            tried,
            failure,
        };
        return show_failure(model, &from, &failed, cx);
    }
    match answer {
        Ok(StartAnswer::AskConsent(question)) => {
            consent::open(model, request, question, on_yes, cx)
        }
        Ok(StartAnswer::OpenParent(parent)) if from.is_page_in(model) => {
            model.open_arrow(&parent, None, cx)
        }
        Ok(StartAnswer::OpenParent(_)) => tell_failure(model, &arrow, &tried, cx),
        Ok(_) | Err(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::{AppContext, TestAppContext};
    use quiver_state::arrow_details::banner::Action;
    use quiver_state::arrow_details::invoke::StartRequest;
    use quiver_state::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
    use quiver_state::consent::ConsentQuestion;
    use quiver_state::core_api::ApiError;
    use quiver_state::Error;

    use super::*;
    use crate::model::Route;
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
    async fn each_answer_leads_where_it_should(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        let (home, game) = (Route::Home, Route::arrow(GAME));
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
                let asked = Asked {
                    request: StartRequest::new(host, GAME, Action::Start),
                    from: AskedFrom::Page(Route::Home),
                };
                answered(model, asked, answer, Rc::new(|_, _| {}), cx);
                let is_asking = model.modals.is_open(CONSENT_MODAL);
                assert_eq!((model.route(), is_asking), (route, asks), "{case}");
            });
        }
    }

    #[gpui::test]
    async fn an_answer_that_comes_late_never_takes_a_person_away(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        let refused = Err(Error::Api(ApiError::new("a service cannot start", 422)));
        let parent = Ok(StartAnswer::OpenParent(APP.into()));
        let told = Some((ToastKind::Error, "Couldn't start game".into()));
        for (answer, toast) in [(parent, told.clone()), (refused, told)] {
            app.update(cx, |model, cx| {
                model.navigate(Route::Library, cx);
                let asked = Asked {
                    request: StartRequest::new("local", GAME, Action::Start),
                    from: AskedFrom::Page(Route::Home),
                };
                answered(model, asked, answer, Rc::new(|_, _| {}), cx);
                assert_eq!(model.route(), &Route::Library);
                assert_eq!(model.toast(), toast);
            });
        }
    }

    #[gpui::test]
    async fn what_was_asked_in_a_window_over_the_page_leaves_the_page_alone(
        cx: &mut TestAppContext
    ) {
        const SETTINGS: &str = "settings";
        let (app, _core) = core_app(cx).await;
        let told = Some((ToastKind::Error, "Couldn't start game".into()));
        let over = cx.new(|_| crate::views::starting::testing::ModalsOf(app.clone()));
        app.update(cx, |model, cx| {
            for (is_open, toast) in [(true, None), (false, told)] {
                match is_open {
                    true => model.open_modal(SETTINGS, over.clone().into(), cx),
                    false => model.close_modal(SETTINGS, cx),
                }
                let asked = Asked {
                    request: StartRequest::new("local", GAME, Action::Start),
                    from: AskedFrom::Modal(SETTINGS),
                };
                let refused = Err(Error::Api(ApiError::new("a service cannot start", 422)));
                answered(model, asked, refused, Rc::new(|_, _| {}), cx);
                assert_eq!((model.route(), model.toast()), (&Route::Home, toast));
            }
        });
    }
}
