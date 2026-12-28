use std::time::Duration;

use gpui::{
    point, px, size, App, Entity, FocusHandle, KeyUpEvent, Keystroke, Modifiers, TestAppContext,
    VisualTestContext, Window,
};
use quiver_state::settings::SettingsTab;
use quiver_state::shell::ShellSettings;
use quiver_theme::Mode;
use quiver_ui::{CameFrom, ConsoleWay};

use super::AppShell;
use crate::demo::testing::demo_app;
use crate::model::{AppModel, Route};
use crate::views::showing::click;
use crate::views::sidebar::Sidebar;
use crate::window::testing::{rooted, wear};

pub(super) const WIDTH: f32 = 1200.0;
pub(super) const HEIGHT: f32 = 800.0;
const SLIDE: Duration = Duration::from_millis(200);

impl AppShell {
    pub(crate) fn sidebar(&self) -> Entity<Sidebar> {
        self.sidebar.clone()
    }

    pub(crate) fn has_keyboard_in_the_sidebar(
        &self,
        window: &Window,
        cx: &App,
    ) -> bool {
        self.sidebar_focus.contains_focused(window, cx)
    }

    pub(crate) fn shown<V: 'static>(&self) -> Option<Entity<V>> {
        let (_, page) = self.page.as_ref()?;
        page.clone().downcast().ok()
    }
}

pub(super) async fn open(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let app = demo_app(cx).await;
    open_with(app, cx)
}

pub(super) fn open_with(
    app: Entity<AppModel>,
    cx: &mut TestAppContext,
) -> (Entity<AppModel>, &mut VisualTestContext) {
    cx.update(|cx| wear(cx, Mode::Light));
    let model = app.clone();
    let (_, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
    cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    (app, cx)
}

pub(super) fn let_it_slide(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(SLIDE);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

pub(super) fn let_the_console_in(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(ConsoleWay::WHOLE_HEIGHT);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

pub(super) fn press(
    selector: &'static str,
    cx: &mut VisualTestContext,
) {
    click(cx, selector);
}

pub(crate) fn place_around_the_window(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) -> FocusHandle {
    let tab = SettingsTab::General;
    app.update(cx, |app, cx| app.navigate(Route::Settings { tab }, cx));
    cx.run_until_parked();
    press("settings.search", cx);
    tap("shift-tab", cx);
    let around_the_grip = cx.update(|window, cx| CameFrom::now(window, cx)?.place(cx));
    around_the_grip.expect("the grip of the sidebar stands in the window alone")
}

pub(crate) fn tap(
    key: &str,
    cx: &mut VisualTestContext,
) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
}

pub(super) fn move_to(
    x: f32,
    y: f32,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::none());
    cx.run_until_parked();
}

pub(super) fn shell_of(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> ShellSettings {
    app.read_with(cx, |app, _| app.shell)
}
