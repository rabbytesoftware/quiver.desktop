use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::settings::{ConfigView, QuiverPart, SettingsTab};
use serde_json::{json, Value};

use super::core::testing::{failure, SentPatches};
use super::core::CoreSettings;
use super::SettingsView;
use crate::demo::settings as demo;
use crate::model::{AppModel, Route};
use crate::views::menus::testing::MenuInHand;
use crate::views::showing::click;
use crate::views::starting::testing::{core_app, wait_for};
use crate::window::testing::rooted;

const CONFIG: &str = "/v0/config";
const WIDTH: f32 = 1440.0;
const HEIGHT: f32 = 3200.0;

pub(super) struct OpenSettings<'a> {
    pub app: Entity<AppModel>,
    pub view: Entity<SettingsView>,
    pub core: Entity<CoreSettings>,
    pub api: FakeCoreApi,
    pub menu: MenuInHand,
    pub window: &'a mut VisualTestContext,
    sent: SentPatches,
}

fn envelope(config: &ConfigView) -> Value {
    json!({
        "running": config.running,
        "configured": config.configured,
        "defaults": config.defaults,
    })
}

impl<'a> OpenSettings<'a> {
    pub fn on(
        tab: SettingsTab,
        cx: &'a mut TestAppContext,
    ) -> Self {
        let (app, api) = core_app(cx);
        Self::of(app, api, tab, cx)
    }

    pub fn of(
        app: Entity<AppModel>,
        api: FakeCoreApi,
        tab: SettingsTab,
        cx: &'a mut TestAppContext,
    ) -> Self {
        api.route(Method::Get, CONFIG, envelope(&demo::config()));
        let menu = cx.update(MenuInHand::install);
        app.update(cx, |app, cx| app.navigate(Route::Settings { tab }, cx));
        let model = app.clone();
        let (view, window) = rooted(cx, |window, cx| SettingsView::new(model, window, cx));
        window.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        window.run_until_parked();
        let sent = SentPatches::default();
        let core = view.read_with(window, |view, _| view.core.clone());
        core.update(window, |core, cx| core.send_through(sent.answering(), cx));
        Self {
            app,
            view,
            core,
            api,
            menu,
            window,
            sent,
        }
    }

    pub async fn with_config(self) -> Self {
        wait_for(&self.core, self.window, |core| core.model.is_some()).await;
        self.window.run_until_parked();
        self
    }

    pub fn show_config(
        &mut self,
        change: impl FnOnce(&mut ConfigView),
    ) {
        let mut config = demo::config();
        change(&mut config);
        self.api.route(Method::Get, CONFIG, envelope(&config));
        self.core.update(self.window, |core, cx| {
            core.engine.loaded(Ok(config));
            core.engine_changed(cx);
        });
        self.window.run_until_parked();
    }

    pub fn find_a_release(
        &mut self,
        part: QuiverPart,
    ) {
        self.end_a_check(part, Ok(Some("v99".into())));
    }

    pub fn fail_the_check(
        &mut self,
        part: QuiverPart,
    ) {
        self.end_a_check(part, Err(failure("no answer")));
    }

    fn end_a_check(
        &mut self,
        part: QuiverPart,
        found: Result<Option<String>, ActionFailure>,
    ) {
        self.core.update(self.window, |core, cx| {
            core.checked(part, found, cx);
        });
        self.window.run_until_parked();
    }

    pub fn typed(
        &self,
        setting: &str,
    ) -> String {
        self.view
            .read_with(self.window, |view, cx| view.fields.typed(setting, cx))
    }

    pub fn press(
        &mut self,
        selector: &str,
    ) {
        click(self.window, selector);
    }

    pub fn pick(
        &mut self,
        select: &str,
        wanted: &str,
    ) {
        self.press(select);
        self.menu.pick(wanted, self.window);
    }

    pub fn type_into(
        &mut self,
        field: &str,
        text: &str,
    ) {
        self.type_without_enter(field, text);
        self.window.simulate_keystrokes("enter");
    }

    pub fn type_without_enter(
        &mut self,
        field: &str,
        text: &str,
    ) {
        self.press(field);
        self.window.simulate_keystrokes("secondary-a");
        self.window.simulate_input(text);
    }

    pub fn leave(self) -> SentPatches {
        self.window.update(|window, _| window.remove_window());
        drop((self.view, self.core));
        self.window.run_until_parked();
        self.sent
    }

    pub async fn sent(&mut self) -> Value {
        let patch = self.sent.next().await;
        wait_for(&self.core, self.window, |core| !core.engine.loading).await;
        self.window.run_until_parked();
        patch
    }

    pub fn app<T>(
        &self,
        read: impl FnOnce(&AppModel) -> T,
    ) -> T {
        self.app.read_with(self.window, |app, _| read(app))
    }
}
