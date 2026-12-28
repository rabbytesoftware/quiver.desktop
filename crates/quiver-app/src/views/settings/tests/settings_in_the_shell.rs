use std::sync::{Arc, Mutex};

use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use quiver_state::core_api::{ApiResult, FakeCoreApi, Method};
use quiver_state::settings::SettingsTab;
use serde_json::{json, Value};
use tokio::sync::Semaphore;

use crate::demo::settings as demo;
use crate::model::{AppModel, Route};
use crate::shell::AppShell;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::refused::testing::is_told_alone;
use crate::views::settings::core::CoreSettings;
use crate::views::settings::testing::{envelope, CONFIG, HEIGHT, WIDTH};
use crate::views::settings::SettingsView;
use crate::views::showing::click;
use crate::views::starting::testing::{core_app, wait_for};
use crate::window::testing::rooted;

const PORTS: &str = "netbridge";
const OK: u16 = 200;

pub struct SettingsInTheShell<'a> {
    pub app: Entity<AppModel>,
    pub core: FakeCoreApi,
    pub answers: Arc<Semaphore>,
    alert: AlertInHand,
    shell: Entity<AppShell>,
    window: &'a mut VisualTestContext,
}

fn keep_what_is_changed(
    core: &FakeCoreApi,
    answers: &Arc<Semaphore>,
) {
    let config = Arc::new(Mutex::new(envelope(&demo::config())));
    let (kept, held) = (Arc::clone(&config), Arc::clone(answers));
    core.route_fn(Method::Get, CONFIG, move |_| {
        let data = Some(config.lock().unwrap().clone());
        async move { Ok(ApiResult { status: OK, data }) }
    });
    core.route_fn(Method::Patch, CONFIG, move |patch| {
        let (kept, held) = (Arc::clone(&kept), Arc::clone(&held));
        async move {
            held.acquire().await.unwrap().forget();
            let ports = patch.unwrap()[PORTS].as_object().unwrap().clone();
            let mut config = kept.lock().unwrap();
            for (port, value) in ports {
                config["configured"][PORTS][port] = value;
            }
            let data = Some(json!({"applied": [], "rejected": []}));
            Ok(ApiResult { status: OK, data })
        }
    });
}

impl<'a> SettingsInTheShell<'a> {
    pub async fn open(cx: &'a mut TestAppContext) -> Self {
        let alert = cx.update(AlertInHand::install);
        let (app, core) = core_app(cx).await;
        app.update(cx, |app, _| app.demo = false);
        let answers = Arc::new(Semaphore::new(0));
        keep_what_is_changed(&core, &answers);
        let model = app.clone();
        let (shell, window) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
        window.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        let mut open = Self {
            app,
            core,
            answers,
            alert,
            shell,
            window,
        };
        open.show_engine().await;
        open
    }

    pub fn go_to(
        &mut self,
        route: Route,
    ) {
        self.app
            .update(self.window, |app, cx| app.navigate(route, cx));
        self.window.run_until_parked();
    }

    pub async fn show_engine(&mut self) {
        self.go_to(Route::Settings {
            tab: SettingsTab::Engine,
        });
        let settings = self.settings();
        wait_for(&settings, self.window, |core| core.model.is_some()).await;
        self.window.run_until_parked();
    }

    pub async fn is_answered(&mut self) {
        let settings = self.settings();
        wait_for(&settings, self.window, |core| !core.engine.loading).await;
        self.window.run_until_parked();
    }

    fn view(&self) -> Entity<SettingsView> {
        self.shell
            .read_with(self.window, |shell, _| shell.shown().unwrap())
    }

    fn settings(&self) -> Entity<CoreSettings> {
        self.view()
            .read_with(self.window, |view, _| view.core.clone())
    }

    pub fn type_into(
        &mut self,
        field: &str,
        text: &str,
    ) {
        click(self.window, field);
        self.window.simulate_keystrokes("secondary-a");
        self.window.simulate_input(text);
    }

    pub fn typed(
        &self,
        setting: &str,
    ) -> String {
        self.view()
            .read_with(self.window, |view, cx| view.fields.typed(setting, cx))
    }

    pub fn press(
        &mut self,
        key: &str,
    ) {
        self.window.simulate_keystrokes(key);
    }

    pub fn changes(&self) -> Vec<Value> {
        self.core.bodies(Method::Patch, CONFIG)
    }

    pub async fn is_told(
        &mut self,
        title: &str,
        reason: &str,
    ) {
        is_told_alone(&self.app, &self.alert, title, reason, self.window).await;
    }

    pub fn is_told_nothing(&mut self) {
        self.window.run_until_parked();
        assert_eq!(self.alert.notice(), None);
        let toast = self.app.read_with(self.window, |app, _| app.toast());
        assert_eq!(toast, None);
    }
}
