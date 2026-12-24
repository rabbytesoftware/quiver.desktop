mod parts;
#[cfg(test)]
mod tests;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Entity, Render, Window};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::domain::ArrowChannel;
use quiver_state::settings::{EngineState, PathStore, SettingsTab, UpdateCard};
use quiver_ui::{ScrollArea, ThemePicker};

use crate::bridge::observe_store;
use crate::model::{AppModel, Route};
use crate::views::remote::RemoteView;
use crate::views::screen_probe;

const PAGE_WIDTH: f32 = 792.0;

pub use parts::{applied_scenario_label, DevMock};

pub struct SettingsView {
    pub(super) app: Entity<AppModel>,
    pub(super) tab: SettingsTab,
    pub(super) engine: EngineState,
    pub(super) path: PathStore,
    pub(super) channels: Option<Result<Vec<ArrowChannel>, ActionFailure>>,
    pub(super) core: UpdateCard,
    pub(super) ports: Option<parts::PortInputs>,
    pub(super) core_inputs: parts::CoreInputs,
    pub(super) picker: Option<Entity<ThemePicker>>,
    remote: Entity<RemoteView>,
    loaded: bool,
}

impl SettingsView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        observe_store(cx, services.arrows.store());
        observe_store(cx, services.host.store());
        cx.observe(&app, |view, app, cx| {
            let route = app.read(cx).route().clone();
            view.follow(&route, cx);
        })
        .detach();
        let route = app.read(cx).route().clone();
        let mut view = Self {
            remote: cx.new(|cx| RemoteView::new(app.clone(), cx)),
            app,
            tab: SettingsTab::default(),
            engine: EngineState::default(),
            path: PathStore::default(),
            channels: None,
            core: UpdateCard::default(),
            ports: None,
            core_inputs: parts::CoreInputs::default(),
            picker: None,
            loaded: false,
        };
        view.follow(&route, cx);
        view
    }

    fn follow(
        &mut self,
        route: &Route,
        cx: &mut Context<Self>,
    ) {
        if let Route::Settings { tab } = route {
            self.tab = *tab;
            self.ensure_loaded(cx);
            cx.notify();
        }
    }

    fn ensure_loaded(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let reads_config = matches!(self.tab, SettingsTab::Engine | SettingsTab::Developer);
        if self.loaded || !reads_config {
            return;
        }
        self.loaded = true;
        if self.app.read(cx).demo {
            self.seed_demo();
            return;
        }
        self.load_engine(cx);
        self.load_channels(cx);
        self.load_path(cx);
    }
}

impl SettingsView {
    fn seed_demo(&mut self) {
        use quiver_state::settings::{ConfigView, PathStatus};
        let config = |disk: bool| {
            serde_json::json!({
                "netbridge": {"ephemeral_port_start": 49152, "ephemeral_port_end": 65535},
                "logger": {"enabled": disk, "level": "info"},
                "arrows": {"self_update_channel": "", "auto_register": false},
            })
        };
        self.engine.loaded(Ok(ConfigView {
            running: config(true),
            configured: config(true),
            defaults: config(true),
            restart_required: Vec::new(),
            corrected: Vec::new(),
        }));
        self.channels = Some(Err(ActionFailure {
            status: None,
            message: String::new(),
        }));
        self.path.loaded(Ok(PathStatus {
            bin_dir: "/home/mock/.quiver/bin".into(),
            on_path: false,
            configured: false,
            files: vec!["/home/mock/.zshrc".into(), "/home/mock/.bashrc".into()],
        }));
    }
}

impl SettingsView {
    fn body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = match self.tab {
            SettingsTab::Remote => return self.remote.clone().into_any_element(),
            SettingsTab::General => parts::general(self, cx).into_any_element(),
            SettingsTab::Appearance => parts::appearance(self, cx).into_any_element(),
            SettingsTab::Engine => parts::engine(self, window, cx).into_any_element(),
            SettingsTab::Developer => parts::developer(self, window, cx).into_any_element(),
        };
        ScrollArea::new("settings.scroll")
            .child(div().max_w(px(PAGE_WIDTH)).p(px(16.)).child(body))
            .into_any_element()
    }
}

impl Render for SettingsView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let body = self.body(window, cx);
        div()
            .id("settings")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .child(parts::tabs_bar(self, cx))
            .child(div().relative().flex_1().min_h_0().child(body))
            .child(screen_probe("settings"))
    }
}
