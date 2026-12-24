use std::time::Duration;

use gpui::{
    point, px, size, Entity, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext,
};
use quiver_state::shell::ShellSettings;
use quiver_theme::Mode;

use super::AppShell;
use crate::demo::testing::demo_app;
use crate::model::AppModel;
use crate::views::sidebar::Sidebar;
use crate::window::testing::{rooted, wear};

pub(super) const WIDTH: f32 = 1200.0;
pub(super) const HEIGHT: f32 = 800.0;
const SLIDE: Duration = Duration::from_millis(200);

impl AppShell {
    pub(crate) fn sidebar(&self) -> Entity<Sidebar> {
        self.sidebar.clone()
    }

    pub(crate) fn shown<V: 'static>(&self) -> Option<Entity<V>> {
        let (_, page) = self.page.as_ref()?;
        page.clone().downcast().ok()
    }
}

pub(super) fn open(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let app = demo_app(cx);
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

pub(super) fn press(
    selector: &'static str,
    cx: &mut VisualTestContext,
) {
    let at = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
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
