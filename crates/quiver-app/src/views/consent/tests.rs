use gpui::{Modifiers, TestAppContext, VisualTestContext};
use quiver_state::arrow_details::banner::Action;
use quiver_state::consent::{ConsentGroup, ConsentPort};
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ConsentPermission, PortProtocol, INTERNET};

use super::*;
use crate::views::starting::testing::{core_app, GAME, START_GAME};

struct Modals {
    app: Entity<AppModel>,
}

impl Render for Modals {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        gpui::div()
            .size_full()
            .children(self.app.read(cx).modals.views().cloned())
    }
}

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

fn asking(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi, &mut VisualTestContext) {
    let (app, core) = core_app(cx);
    app.update(cx, |model, cx| {
        let request = StartRequest::new("local", GAME, Action::Start);
        open(model, request, question(), cx);
    });
    let shown = app.clone();
    let (_, window) = cx.add_window_view(move |_, _| Modals { app: shown });
    window.run_until_parked();
    (app, core, window)
}

fn press(
    window: &mut VisualTestContext,
    button: &'static str,
) {
    let bounds = window.debug_bounds(button).unwrap();
    window.simulate_click(bounds.center(), Modifiers::none());
}

fn is_asking(
    app: &Entity<AppModel>,
    window: &VisualTestContext,
) -> bool {
    app.read_with(window, |model, _| model.modals.is_open(CONSENT_MODAL))
}

#[gpui::test]
fn cancel_and_closing_run_nothing(cx: &mut TestAppContext) {
    let (app, core, window) = asking(cx);
    press(window, CANCEL);
    assert!(!is_asking(&app, window));
    app.update(window, |model, cx| {
        let request = StartRequest::new("local", GAME, Action::Start);
        open(model, request, question(), cx);
    });
    window.update(|window, _| window.refresh());
    window.run_until_parked();
    window.simulate_keystrokes("escape");
    assert!(!is_asking(&app, window));
    assert_eq!(core.calls(), []);
}

#[gpui::test]
async fn the_verb_starts_the_arrow_with_what_was_allowed(cx: &mut TestAppContext) {
    let (app, core, window) = asking(cx);
    press(window, CONFIRM);
    assert!(!is_asking(&app, window));
    core.wait_call(Method::Post, START_GAME).await;
}
