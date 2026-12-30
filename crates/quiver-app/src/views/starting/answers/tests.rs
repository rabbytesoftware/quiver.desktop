use std::rc::Rc;

use gpui::TestAppContext;
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
use quiver_state::arrow_details::variable_form::FieldError;
use quiver_state::consent::ConsentQuestion;
use quiver_state::core_api::ApiError;
use quiver_ui::AlertAnswer;

use super::*;
use crate::model::Route;
use crate::views::consent::CONSENT_MODAL;
use crate::views::refused::testing::{notice, Refusals};
use crate::views::starting::testing::{core_app, GAME};

const APP: &str = "github.com/char2cs/crowbar";
const TITLE: &str = "Couldn't start game";
const CORE_SAID: &str = "A service cannot start.";
const ANOTHER_HOST: &str = "Another host is in use.";

fn question() -> StartAnswer {
    StartAnswer::AskConsent(ConsentQuestion {
        arrow: "Game".into(),
        action: Action::Start,
        groups: Vec::new(),
        permissions: Vec::new(),
    })
}

fn no_file() -> StartAnswer {
    StartAnswer::ReleaseFailed(ReleaseFailure {
        kind: ReleaseResolveErrorKind::NoAsset,
        detail: String::new(),
    })
}

fn refused() -> quiver_state::Result<StartAnswer> {
    Err(Error::Api(ApiError::new("a service cannot start", 422)))
}

fn parent() -> StartAnswer {
    StartAnswer::OpenParent(APP.into())
}

fn answer_on(
    host: &str,
    answer: quiver_state::Result<StartAnswer>,
    from: AskedFrom,
    app: &gpui::Entity<AppModel>,
    refusals: &mut Refusals,
) {
    app.update(refusals.window, |model, cx| {
        let request = StartRequest::new(host, GAME, Action::Start);
        let asked = Asked { request, from };
        answered(model, asked, answer, Rc::new(|_, _| {}), cx);
    });
    refusals.window.run_until_parked();
}

#[gpui::test]
async fn an_answer_that_is_no_refusal_opens_no_alert(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let replaced = Error::Replaced {
        namespace: GAME.into(),
    };
    let (home, app_page) = (Route::Home, Route::arrow(APP));
    for (host, answer, route, asks) in [
        ("local", Ok(StartAnswer::Sent), &home, false),
        ("local", Ok(StartAnswer::UnderWay), &home, false),
        ("local", Ok(StartAnswer::UpToDate), &home, false),
        ("local", Ok(question()), &home, true),
        ("local", Ok(parent()), &app_page, false),
        ("local", Err(replaced), &home, false),
        ("another", Ok(StartAnswer::Sent), &home, false),
    ] {
        let case = format!("{host} {answer:?}");
        app.update(refusals.window, |model, cx| {
            model.navigate(Route::Home, cx);
            model.close_modal(CONSENT_MODAL, cx);
        });
        let from = AskedFrom::Page(Route::Home);
        answer_on(host, answer, from, &app, &mut refusals);
        app.read_with(refusals.window, |model, _| {
            let is_asking = model.modals.is_open(CONSENT_MODAL);
            assert_eq!((model.route(), is_asking), (route, asks), "{case}");
            assert_eq!(model.toast(), None, "{case}");
        });
        assert_eq!(refusals.alert.notice(), None, "{case}");
        assert_eq!(refusals.alert.question(), None, "{case}");
    }
}

#[gpui::test]
async fn each_refusal_is_told_where_the_person_is_and_leaves_the_page_alone(
    cx: &mut TestAppContext
) {
    let (app, _core) = core_app(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let missing = "crowbar isn't installed.";
    let file = "This Quiver release doesn't include a download for this computer.";
    let other = || StartAnswer::OtherPlatform("linux/amd64".into());
    let values = || StartAnswer::FixValues(vec![("PORT".into(), FieldError::NotANumber)]);
    let on_the_page = AskedFrom::Page(Route::Home);
    let on_another = AskedFrom::Page(Route::Library);
    for (host, from, answer, reason) in [
        ("local", &on_the_page, refused(), CORE_SAID),
        ("local", &on_another, refused(), CORE_SAID),
        ("local", &AskedFrom::Elsewhere, refused(), CORE_SAID),
        (
            "local",
            &on_the_page,
            Ok(other()),
            "Not made for Linux · x86_64.",
        ),
        ("local", &on_the_page, Ok(no_file()), file),
        ("local", &on_the_page, Err(Error::HostChanged), ANOTHER_HOST),
        ("local", &on_another, Ok(parent()), missing),
        ("another", &on_the_page, refused(), CORE_SAID),
        ("another", &on_the_page, Ok(question()), ANOTHER_HOST),
        ("another", &on_the_page, Ok(parent()), ANOTHER_HOST),
        ("another", &on_the_page, Ok(other()), ANOTHER_HOST),
        ("another", &on_the_page, Ok(values()), ANOTHER_HOST),
    ] {
        answer_on(host, answer, from.clone(), &app, &mut refusals);
        refusals.is_told_alone(TITLE, reason).await;
        app.read_with(refusals.window, |model, _| {
            assert_eq!(model.route(), &Route::Home);
            assert!(!model.modals.is_open(CONSENT_MODAL));
        });
    }
}

#[gpui::test]
async fn values_that_are_wrong_are_a_question(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let mut refusals = Refusals::of(&app, cx);
    let answer = StartAnswer::FixValues(vec![("PORT".into(), FieldError::NotANumber)]);
    let from = AskedFrom::Page(Route::Home);
    answer_on("local", Ok(answer), from, &app, &mut refusals);
    let asked = refusals.alert.question().unwrap();
    let words = (asked.title, asked.message, asked.go, asked.cancel);
    let wanted = [TITLE, "PORT: Enter a number.", "Configure", "Cancel"];
    let [title, message, go, cancel] = wanted.map(Into::into);
    assert_eq!(words, (title, message, go, cancel));
    refusals.alert.answer(AlertAnswer::Go, refusals.window);
    app.read_with(refusals.window, |model, _| {
        assert_eq!(model.route(), &Route::arrow(GAME));
    });
}

#[gpui::test]
async fn the_name_a_press_knows_is_the_one_that_is_told(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let refusals = Refusals::of(&app, cx);
    app.update(refusals.window, |model, cx| {
        let request = StartRequest::new("local", GAME, Action::Install).named("osu!");
        let from = AskedFrom::Page(Route::Home);
        let asked = Asked { request, from };
        answered(model, asked, refused(), Rc::new(|_, _| {}), cx);
    });
    refusals.window.run_until_parked();
    let told = notice("Couldn't install osu!", CORE_SAID);
    assert_eq!(refusals.alert.notice(), Some(told));
}
