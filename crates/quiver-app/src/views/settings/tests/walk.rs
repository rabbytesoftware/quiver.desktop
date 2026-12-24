use gpui::{
    point, px, size, Bounds, Context, Entity, FocusHandle, Pixels, TestAppContext,
    VisualTestContext,
};
use quiver_state::settings::{PatchResult, SettingsTab};

use crate::demo::settings as demo;
use crate::model::{AppModel, Route};
use crate::shell::testing::tap;
use crate::shell::AppShell;
use crate::views::remote::testing::app_with_lab;
use crate::views::settings::core::testing::list_two_versions;
use crate::views::settings::core::CoreSettings;
use crate::views::settings::testing::change_all;
use crate::views::settings::SettingsView;
use crate::views::showing::click;
use crate::window::testing::rooted;

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 600.0;
const ABOVE_THE_PAGE: [&str; 6] = [
    "settings.search",
    "settings.tab.general",
    "settings.tab.appearance",
    "settings.tab.remote",
    "settings.tab.engine",
    "settings.tab.developer",
];

pub struct Walk<'a> {
    app: Entity<AppModel>,
    shell: Entity<AppShell>,
    window: &'a mut VisualTestContext,
}

impl<'a> Walk<'a> {
    pub async fn on(
        tab: SettingsTab,
        cx: &'a mut TestAppContext,
    ) -> Self {
        let (app, _) = app_with_lab(cx).await;
        list_two_versions(&app, cx);
        Self::of(app, tab, cx)
    }

    pub fn of(
        app: Entity<AppModel>,
        tab: SettingsTab,
        cx: &'a mut TestAppContext,
    ) -> Self {
        cx.update(crate::menu::install);
        app.update(cx, |app, cx| app.navigate(Route::Settings { tab }, cx));
        let model = app.clone();
        let (shell, window) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
        window.update(|window, _| window.activate_window());
        window.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        window.run_until_parked();
        Self { app, shell, window }
    }

    pub fn is_as_wide_as(
        &mut self,
        width: f32,
    ) {
        self.window.simulate_resize(size(px(width), px(HEIGHT)));
        self.window.run_until_parked();
    }

    pub fn bounds(
        &mut self,
        selector: &'static str,
    ) -> Bounds<Pixels> {
        let bounds = self.window.debug_bounds(selector);
        bounds.unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    pub fn go_to(
        &mut self,
        tab: SettingsTab,
    ) {
        self.app.update(self.window, |app, cx| {
            app.navigate(Route::Settings { tab }, cx);
        });
        self.window.run_until_parked();
    }

    pub fn route(&self) -> Route {
        self.app
            .read_with(self.window, |app, _| app.route().clone())
    }

    pub fn press(
        &mut self,
        selector: &str,
    ) {
        click(self.window, selector);
        self.window.run_until_parked();
    }

    pub fn tap(
        &mut self,
        key: &str,
    ) {
        tap(key, self.window);
    }

    pub fn change_the_config(&mut self) {
        let mut config = demo::config();
        change_all(&mut config.configured);
        self.with_core(|core, cx| {
            core.engine.loaded(Ok(config));
            core.engine_changed(cx);
        });
    }

    pub fn reset_the_config(&mut self) {
        let result = PatchResult {
            applied: Vec::new(),
            rejected: Vec::new(),
        };
        self.with_core(|core, cx| {
            core.engine.patched(Ok((result, demo::config())));
            core.engine_changed(cx);
        });
    }

    pub fn read_core<T>(
        &mut self,
        read: impl FnOnce(&CoreSettings) -> T,
    ) -> T {
        let core = self.core();
        core.read_with(self.window, |core, _| read(core))
    }

    fn core(&self) -> Entity<CoreSettings> {
        let shell = &self.shell;
        let view = shell.read_with(self.window, |shell, _| shell.shown::<SettingsView>());
        view.unwrap()
            .read_with(self.window, |view, _| view.core.clone())
    }

    pub fn with_core(
        &mut self,
        change: impl FnOnce(&mut CoreSettings, &mut Context<CoreSettings>),
    ) {
        let core = self.core();
        core.update(self.window, change);
        self.window.run_until_parked();
    }

    pub fn focused(&mut self) -> Option<FocusHandle> {
        self.window.update(|window, cx| window.focused(cx))
    }

    pub fn walk_to(
        &mut self,
        stop: &str,
        presses: usize,
    ) {
        self.press(ABOVE_THE_PAGE[0]);
        for _ in 0..presses {
            self.tap("tab");
        }
        self.standing_on(stop);
    }

    pub fn there_and_back(
        &mut self,
        controls: &[&str],
    ) {
        let stops = [&ABOVE_THE_PAGE[..], controls].concat();
        self.press(stops[0]);
        let mut handles = vec![self.standing_on(stops[0])];
        for stop in &stops[1..] {
            self.tap("tab");
            handles.push(self.standing_on(stop));
        }
        self.tap("tab");
        self.standing_on("sidebar.toggle");
        for (stop, handle) in stops.iter().zip(handles).rev() {
            self.tap("shift-tab");
            assert_eq!(self.standing_on(stop), handle, "back to {stop}");
        }
    }

    pub fn standing_on(
        &mut self,
        stop: &str,
    ) -> FocusHandle {
        let ring: &'static str = Box::leak(format!("{stop}-focused").into_boxed_str());
        let seen = self.window.debug_bounds(ring);
        let seen = seen.unwrap_or_else(|| panic!("{stop} is not reached"));
        assert!(
            seen.is_contained_within(&window_bounds()),
            "{stop} is at {seen:?}"
        );
        self.focused().unwrap()
    }
}

fn window_bounds() -> Bounds<Pixels> {
    Bounds::new(point(px(0.0), px(0.0)), size(px(WIDTH), px(HEIGHT)))
}
