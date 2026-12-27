use std::future::Future;
use std::time::Duration;

use gpui::{App, Entity, Task, Window};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::domain::ArrowDetail;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::sidebar::{ArrowNow, MenuCommand, MenuLine};
use quiver_ui::MenuPlace;

use super::show;
use crate::demo;
use crate::model::{AppModel, ArrowDialog};
use crate::views::starting::{self, AskedFrom};

const LONGEST_WAIT: Duration = Duration::from_secs(2);

pub struct ArrowAsked {
    app: Entity<AppModel>,
    host: String,
    arrow: String,
    place: MenuPlace,
}

impl ArrowAsked {
    pub fn new(
        app: &Entity<AppModel>,
        host: &str,
        arrow: &str,
    ) -> Self {
        Self {
            app: app.clone(),
            host: host.to_owned(),
            arrow: arrow.to_owned(),
            place: MenuPlace::default(),
        }
    }

    pub fn at(
        mut self,
        place: MenuPlace,
    ) -> Self {
        self.place = place;
        self
    }

    pub fn read_and_show(
        self,
        lines: impl FnOnce(&ArrowNow<'_>, &AppModel) -> Vec<MenuLine> + 'static,
        on_close: impl FnOnce(Option<MenuCommand>, &mut Window, &mut App) + 'static,
        window: &Window,
        cx: &App,
    ) -> Task<()> {
        let detail = self.read(cx);
        window.spawn(cx, async move |cx| {
            let detail = detail.await;
            let shown = cx.update(|window, cx| {
                self.show(detail.as_ref(), lines, on_close, window, cx);
            });
            if shown.is_err() {
                log::debug!("the window closed before the menu of its arrow opened");
            }
        })
    }

    pub fn show(
        self,
        read: Option<&ArrowDetail>,
        lines: impl FnOnce(&ArrowNow<'_>, &AppModel) -> Vec<MenuLine>,
        on_close: impl FnOnce(Option<MenuCommand>, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.is_on_its_host(cx) {
            return on_close(None, window, cx);
        }
        let lines = self.look_at(read, lines, cx);
        let model = self.app.read(cx);
        let translator = model.translator;
        let place = self.place;
        let read = read.cloned();
        let on_close = move |picked: Option<MenuCommand>, window: &mut Window, cx: &mut App| {
            let carry_out = |command| self.carry_out(command, read.as_ref(), window, cx);
            let left = picked.and_then(carry_out);
            on_close(left, window, cx);
        };
        show(place, &lines, &translator, on_close, window, cx);
    }

    pub fn read(
        &self,
        cx: &App,
    ) -> impl Future<Output = Option<ArrowDetail>> {
        let model = self.app.read(cx);
        let row = model.services.arrows.row_named(&self.arrow);
        let of_the_demo = row
            .filter(|_| model.demo)
            .map(|row| demo::arrow::detail(&row));
        let (api, arrow) = (model.services.api.clone(), self.arrow.clone());
        let reading = model.handle().spawn(async move {
            if of_the_demo.is_some() {
                return of_the_demo;
            }
            let detail = fetch_arrow_detail(api.as_ref(), &arrow);
            match tokio::time::timeout(LONGEST_WAIT, detail).await {
                Ok(Ok(detail)) => Some(detail),
                Ok(Err(error)) => {
                    let reason = error.without_what_core_said();
                    log::warn!("the menu of {arrow} has no methods: {reason}");
                    None
                }
                Err(_) => {
                    log::warn!("the menu of {arrow} has no methods: no answer in time");
                    None
                }
            }
        });
        async move { reading.await.ok().flatten() }
    }

    pub fn look_at<T>(
        &self,
        read: Option<&ArrowDetail>,
        look: impl FnOnce(&ArrowNow<'_>, &AppModel) -> T,
        cx: &App,
    ) -> T {
        let model = self.app.read(cx);
        let services = &model.services;
        let row = services.arrows.row_of_card(&self.arrow);
        let listed = row.as_ref().map_or(&self.arrow, |row| &row.namespace);
        let now = ArrowNow {
            read,
            row: row.as_ref(),
            entries: &services.arrows.entries(),
            is_leaving: services.arrows.is_being_removed(listed),
            downloads: &services.downloads.of(&self.host),
            platform: &services.host.platform().unwrap_or_default(),
        };
        look(&now, model)
    }

    pub fn is_on_its_host(
        &self,
        cx: &App,
    ) -> bool {
        self.app.read(cx).services.host.id() == self.host
    }

    fn open_dialog(
        &self,
        dialog: ArrowDialog,
        cx: &mut App,
    ) {
        self.app
            .update(cx, |app, cx| app.open_arrow(&self.arrow, Some(dialog), cx));
    }

    fn remove(
        &self,
        removal: Removal,
        asked_about: Option<&ArrowDetail>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.look_at(asked_about, |now, _| now.still_offers(removal), cx) {
            return log::info!("{} no longer allows its removal", self.arrow);
        }
        let from = AskedFrom::page_of(self.app.read(cx));
        starting::remove_from(&self.app, &self.arrow, removal, from, window, cx);
    }

    fn carry_out(
        &self,
        command: MenuCommand,
        read: Option<&ArrowDetail>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<MenuCommand> {
        if !self.is_on_its_host(cx) {
            log::warn!(
                "{} is on {}, which is no longer in use",
                self.arrow,
                self.host
            );
            return None;
        }
        match command {
            MenuCommand::Act(action) => {
                let request = StartRequest::new(&self.host, &self.arrow, action);
                starting::start(&self.app, request, cx);
            }
            MenuCommand::OpenWindow => {
                self.app
                    .update(cx, |app, cx| app.open_own_window(&self.arrow, cx));
            }
            MenuCommand::ArrowSettings => self.open_dialog(ArrowDialog::Settings, cx),
            MenuCommand::Inspect => self.open_dialog(ArrowDialog::Inspect, cx),
            MenuCommand::Remove(removal) => self.remove(removal, read, window, cx),
            left => return Some(left),
        }
        None
    }
}

#[cfg(test)]
mod tests {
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
            "user_installed": true, "methods": []
        })
    }

    #[gpui::test]
    async fn a_command_runs_on_the_host_and_the_rest_is_handed_on(cx: &mut TestAppContext) {
        let mut asking = Asking::new(cx).await;
        asking.core.route(Method::Get, DETAIL, running());
        asking.ask().await;
        assert_eq!(asking.menu.labels(), ["Open", "Stop", "Settings…"]);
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
    async fn a_pick_after_the_host_changed_does_nothing(cx: &mut TestAppContext) {
        let mut asking = Asking::new(cx).await;
        asking.core.route(Method::Get, DETAIL, running());
        for label in ["Stop", "Open"] {
            asking.go_to(LOCAL_CONNECTION_ID);
            asking.ask().await;
            asking.go_to(ANOTHER_HOST);
            asking.menu.pick(label, asking.cx);
            assert_eq!(asking.core.calls_to(Method::Post, STOP_GAME), 0);
            assert_eq!(asking.closed.take(), [None]);
        }
    }

    fn resting(state: &str) -> serde_json::Value {
        json!({
            "namespace": GAME, "name": "Game", "description": "", "state": state,
            "user_installed": true, "methods": []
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
        assert_eq!(asking.menu.labels(), ["Open", "Settings…", "Uninstall"]);
        asking.menu.pick("Uninstall", asking.cx);
        asking.core.wait_call(Method::Post, UNINSTALL_GAME).await;
        assert_eq!(asking.closed.take(), [None]);
    }

    #[gpui::test]
    async fn an_arrow_that_started_while_its_menu_was_open_is_not_uninstalled(
        cx: &mut TestAppContext
    ) {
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
    async fn a_card_that_spells_the_arrow_differently_removes_the_same_row(
        cx: &mut TestAppContext
    ) {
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
        assert_eq!(asking.menu.labels(), ["Open", "Settings…", "Uninstall"]);
        assert!(is_offered);
        app.read_with(asking.cx, |app, _| {
            let arrows = &app.services.arrows;
            assert!(arrows.begin_removal(ROW, Removal::Uninstall).is_some());
        });
        asking.ask().await;
        assert_eq!(asking.menu.labels(), ["Open", "Settings…"]);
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
}
