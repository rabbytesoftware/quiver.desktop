use std::cell::RefCell;

use gpui::{TestAppContext, VisualTestContext};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::PlatformCheck;
use quiver_state::consent::{ConsentGroup, ConsentPort};
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ConsentPermission, PortProtocol, INTERNET};

use super::*;
use crate::views::starting;
use crate::views::starting::testing::{core_app, press, wait_for, ModalsOf, GAME, START_GAME};

fn question() -> ConsentQuestion {
    ConsentQuestion {
        arrow: "Game".into(),
        action: Action::Start,
        groups: vec![ConsentGroup {
            kind: INTERNET.into(),
            service: None,
            ports: vec![ConsentPort {
                name: "GAME_PORT".into(),
                protocol: Some(PortProtocol::Udp),
            }],
        }],
        permissions: vec![ConsentPermission {
            kind: INTERNET.into(),
            arrow: GAME.into(),
            ports: vec!["GAME_PORT".into()],
        }],
    }
}

fn ask_on(
    host: &str,
    model: &mut AppModel,
    cx: &mut Context<AppModel>,
) {
    let app = cx.entity();
    let on_yes = Rc::new(move |request, cx: &mut App| starting::start(&app, request, cx));
    let request = StartRequest::new(host, GAME, Action::Start);
    open(model, request, question(), on_yes, cx);
}

async fn asking(
    cx: &mut TestAppContext
) -> (Entity<AppModel>, FakeCoreApi, &mut VisualTestContext) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |model, cx| {
        ask_on("local", model, cx);
    });
    let shown = app.clone();
    let (_, window) = cx.add_window_view(move |_, _| ModalsOf(shown));
    window.run_until_parked();
    (app, core, window)
}

fn is_asking(
    app: &Entity<AppModel>,
    window: &VisualTestContext,
) -> bool {
    app.read_with(window, |model, _| model.modals.is_open(CONSENT_MODAL))
}

#[gpui::test]
async fn cancel_and_closing_run_nothing(cx: &mut TestAppContext) {
    let (app, core, window) = asking(cx).await;
    press(window, CANCEL);
    assert!(!is_asking(&app, window));
    app.update(window, |model, cx| {
        ask_on("local", model, cx);
    });
    window.update(|window, _| window.refresh());
    window.run_until_parked();
    window.simulate_keystrokes("escape");
    assert!(!is_asking(&app, window));
    assert_eq!(core.calls(), []);
}

#[gpui::test]
async fn the_verb_starts_the_arrow_with_what_was_allowed(cx: &mut TestAppContext) {
    let (app, core, window) = asking(cx).await;
    press(window, CONFIRM);
    assert!(!is_asking(&app, window));
    core.wait_call(Method::Post, START_GAME).await;
}

#[gpui::test]
async fn the_yes_keeps_the_answer_about_another_platform(cx: &mut TestAppContext) {
    let (app, _core) = core_app(cx).await;
    let accepted = StartRequest {
        platform_check: PlatformCheck::Accepted,
        ..StartRequest::new("local", GAME, Action::Start)
    };
    let sent = Rc::new(RefCell::new(None));
    let (request, heard) = (accepted.clone(), sent.clone());
    app.update(cx, |model, cx| {
        let on_yes = Rc::new(move |request, _: &mut App| {
            heard.replace(Some(request));
        });
        open(model, request, question(), on_yes, cx);
    });
    let (_, window) = cx.add_window_view(move |_, _| ModalsOf(app));
    window.run_until_parked();
    press(window, CONFIRM);
    let expected = StartRequest {
        allowed: question().permissions,
        ..accepted
    };
    assert_eq!(sent.take(), Some(expected));
}

#[gpui::test]
async fn another_host_closes_the_question_of_the_last_one(cx: &mut TestAppContext) {
    let (app, core, window) = asking(cx).await;
    app.update(window, |model, _| model.services.host.enter("home-lab"));
    wait_for(&app, window, |model| !model.modals.is_open(CONSENT_MODAL)).await;
    app.update(window, |model, cx| ask_on("local", model, cx));
    assert!(!is_asking(&app, window));
    assert_eq!(core.calls(), []);
}
