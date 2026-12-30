use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{TestAppContext, VisualTestContext};
use quiver_state::core_api::{ApiResult, FakeCoreApi, Method};
use quiver_state::domain::{
    ActiveRun, ArrowState, ArrowSurface, ConnectionStatus, RuntimeUpdate, SurfaceMode,
    LOCAL_CONNECTION_ID,
};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::sidebar::ArrowMenu;
use quiver_ui::AlertAnswer;
use serde_json::json;
use tokio::sync::Notify;

use super::*;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::menus::testing::MenuInHand;
use crate::views::refused::testing::Refusals;
use crate::views::showing::show as show_view;
use crate::views::starting::testing::{
    core_app, is_not_installed, keep, GAME, GAME_PATH, STOP_GAME, UNINSTALL_GAME,
};

const DETAIL: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
const ANOTHER_HOST: &str = "lab";

type Closed = Rc<RefCell<Vec<Option<MenuCommand>>>>;

struct Asking<'a> {
    app: Entity<AppModel>,
    core: FakeCoreApi,
    menu: MenuInHand,
    closed: Closed,
    cx: &'a mut VisualTestContext,
}

impl<'a> Asking<'a> {
    async fn new(cx: &'a mut TestAppContext) -> Self {
        let menu = cx.update(MenuInHand::install);
        let (app, core) = core_app(cx).await;
        app.update(cx, |app, _| app.demo = false);
        let (_, cx) = show_view(cx, |_| gpui::Empty);
        Self {
            app,
            core,
            menu,
            closed: Closed::default(),
            cx,
        }
    }

    fn ask(&mut self) -> Task<()> {
        let asked = ArrowAsked::new(&self.app, LOCAL_CONNECTION_ID, GAME);
        let closed = self.closed.clone();
        self.cx.update(|window, cx| {
            asked.read_and_show(
                |now, _| ArrowMenu::of(now.detail().unwrap_or_default(), now).of_card(),
                move |command, _, _| closed.borrow_mut().push(command),
                window,
                cx,
            )
        })
    }

    fn go_to(
        &mut self,
        host: &str,
    ) {
        self.app
            .read_with(self.cx, |app, _| app.services.host.enter(host));
    }
}

fn running() -> serde_json::Value {
    json!({
        "namespace": GAME, "name": "Game", "description": "", "state": "running",
        "user_installed": true
    })
}

#[gpui::test]
async fn a_command_runs_on_the_host_and_the_rest_is_handed_on(cx: &mut TestAppContext) {
    let mut asking = Asking::new(cx).await;
    asking.core.route(Method::Get, DETAIL, running());
    asking.ask().await;
    assert_eq!(
        asking.menu.labels(),
        ["Open", "Stop", "Restart", "Settings…", "Inspect…"]
    );
    asking.menu.pick("Stop", asking.cx);
    asking.core.wait_call(Method::Post, STOP_GAME).await;
    asking.ask().await;
    asking.menu.pick("Open", asking.cx);
    let closed = asking.closed.take();
    assert_eq!(closed, [None, Some(MenuCommand::OpenPage)]);
}

#[gpui::test]
async fn an_answer_that_comes_after_the_host_changed_opens_nothing(cx: &mut TestAppContext) {
    let mut asking = Asking::new(cx).await;
    let answers = Arc::new(Notify::new());
    let held = answers.clone();
    asking.core.route_fn(Method::Get, DETAIL, move |_| {
        let held = held.clone();
        async move {
            held.notified().await;
            let data = Some(running());
            Ok(ApiResult { status: 200, data })
        }
    });
    let opened = asking.ask();
    asking.core.wait_call(Method::Get, DETAIL).await;
    asking.go_to(ANOTHER_HOST);
    answers.notify_one();
    opened.await;
    assert_eq!(asking.menu.labels(), Vec::<String>::new());
    assert_eq!(asking.closed.take(), [None]);
}

#[gpui::test]
async fn a_pick_after_the_host_changed_is_told_and_does_nothing(cx: &mut TestAppContext) {
    let mut asking = Asking::new(cx).await;
    asking.core.route(Method::Get, DETAIL, running());
    let mut refusals = Refusals::of(&asking.app, asking.cx);
    for (label, title) in [
        ("Stop", "Couldn't stop Game"),
        ("Open", "Couldn't load this arrow"),
    ] {
        asking.go_to(LOCAL_CONNECTION_ID);
        asking.ask().await;
        asking.go_to(ANOTHER_HOST);
        asking.menu.pick(label, asking.cx);
        assert_eq!(asking.core.calls_to(Method::Post, STOP_GAME), 0);
        assert_eq!(asking.closed.take(), [None]);
        refusals
            .is_told_alone(title, "Another host is in use.")
            .await;
    }
}

fn resting(state: &str) -> serde_json::Value {
    json!({
        "namespace": GAME, "name": "Game", "description": "", "state": state,
        "user_installed": true
    })
}

#[gpui::test]
async fn uninstall_in_the_menu_does_what_the_settings_do(cx: &mut TestAppContext) {
    let mut asking = Asking::new(cx).await;
    asking.app.read_with(asking.cx, |app, _| {
        app.services.status.set_status(ConnectionStatus::Ready);
        keep(app, &[(GAME, None)]);
    });
    asking.core.route(Method::Get, DETAIL, resting("ready"));
    asking.ask().await;
    assert_eq!(
        asking.menu.labels(),
        ["Open", "Start", "Settings…", "Inspect…", "Uninstall"]
    );
    asking.menu.pick("Uninstall", asking.cx);
    asking.core.wait_call(Method::Post, UNINSTALL_GAME).await;
    assert_eq!(asking.closed.take(), [None]);
}

#[gpui::test]
async fn an_arrow_that_started_while_its_menu_was_open_is_not_uninstalled(cx: &mut TestAppContext) {
    let mut asking = Asking::new(cx).await;
    asking.app.read_with(asking.cx, |app, _| {
        app.services.status.set_status(ConnectionStatus::Ready);
        keep(app, &[(GAME, None)]);
    });
    asking.core.route(Method::Get, DETAIL, resting("ready"));
    asking.ask().await;
    asking
        .app
        .read_with(asking.cx, |app, _| shows_its_interface(app));
    asking.menu.pick("Uninstall", asking.cx);
    assert_eq!(asking.core.calls_to(Method::Post, UNINSTALL_GAME), 0);
}

#[gpui::test]
async fn what_is_not_installed_leaves_the_library_after_the_question_of_the_settings(
    cx: &mut TestAppContext
) {
    let mut asking = Asking::new(cx).await;
    let alert = asking.cx.update(|_, cx| AlertInHand::install(cx));
    asking.app.read_with(asking.cx, |app, _| {
        app.services.status.set_status(ConnectionStatus::Ready);
        keep(app, &[(GAME, None)]);
        app.services.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state: ArrowState::Absent,
            ..RuntimeUpdate::default()
        });
    });
    is_not_installed(&asking.core);
    asking.ask().await;
    asking.menu.pick("Remove from Library", asking.cx);
    let title = alert.question().map(|question| question.title);
    assert_eq!(title, Some("Remove game?".into()));
    assert_eq!(asking.core.calls_to(Method::Delete, GAME_PATH), 0);
    alert.answer(AlertAnswer::Go, asking.cx);
    asking.core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
async fn a_card_that_spells_the_arrow_differently_removes_the_same_row(cx: &mut TestAppContext) {
    const ROW: &str = "github.com/Acme/Game@stable";
    let mut asking = Asking::new(cx).await;
    asking.app.read_with(asking.cx, |app, _| {
        app.services.status.set_status(ConnectionStatus::Ready);
        keep(app, &[(ROW, None)]);
    });
    asking.core.route(Method::Get, DETAIL, resting("ready"));
    asking.ask().await;
    let app = asking.app.clone();
    let is_offered = asking.cx.update(|_, cx| {
        let asked = ArrowAsked::new(&app, LOCAL_CONNECTION_ID, GAME);
        asked.look_at(None, |now, _| now.still_offers(Removal::Uninstall), cx)
    });
    assert_eq!(
        asking.menu.labels(),
        ["Open", "Start", "Settings…", "Inspect…", "Uninstall"]
    );
    assert!(is_offered);
    app.read_with(asking.cx, |app, _| {
        let arrows = &app.services.arrows;
        assert!(arrows.begin_removal(ROW, Removal::Uninstall).is_some());
    });
    asking.ask().await;
    assert_eq!(
        asking.menu.labels(),
        ["Open", "Start", "Settings…", "Inspect…"]
    );
}

#[gpui::test]
async fn after_an_uninstall_that_only_the_answer_knows_failed_the_arrow_can_leave(
    cx: &mut TestAppContext
) {
    let mut asking = Asking::new(cx).await;
    let alert = asking.cx.update(|_, cx| AlertInHand::install(cx));
    asking.app.read_with(asking.cx, |app, _| {
        app.services.status.set_status(ConnectionStatus::Ready);
        keep(app, &[(GAME, None)]);
    });
    let mut answer = resting("ready");
    answer["last_return"] = json!({"method": "_uninstall", "outcome": "failed"});
    asking.core.route(Method::Get, DETAIL, answer);
    asking.ask().await;
    asking.menu.pick("Remove from Library", asking.cx);
    let title = alert.question().map(|question| question.title);
    assert_eq!(title, Some("Remove game?".into()));
}

fn shows_its_interface(app: &AppModel) {
    let arrows = &app.services.arrows;
    arrows.set_catalog(&[ArrowCatalogRecord {
        namespace: GAME.into(),
        ..ArrowCatalogRecord::default()
    }]);
    arrows.apply_runtime_update(RuntimeUpdate {
        namespace: GAME.into(),
        state: ArrowState::Running,
        active_run: Some(ActiveRun {
            surface: Some(ArrowSurface {
                mode: SurfaceMode::Listen,
                path: "/".into(),
                ready: true,
            }),
            ..ActiveRun::default()
        }),
        ..RuntimeUpdate::default()
    });
}

#[gpui::test]
async fn the_window_of_an_interface_that_answers_opens_from_the_menu(cx: &mut TestAppContext) {
    let mut asking = Asking::new(cx).await;
    asking.app.read_with(asking.cx, |app, _| {
        app.services.status.set_status(ConnectionStatus::Ready);
        shows_its_interface(app);
    });
    asking.core.route(Method::Get, DETAIL, running());
    asking.ask().await;
    asking.menu.pick("Open in its own window", asking.cx);
    asking.app.read_with(asking.cx, |app, _| {
        assert!(app.hosting.holds(LOCAL_CONNECTION_ID, GAME));
    });
}
