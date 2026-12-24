use gpui::{px, size, Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext};
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};

use crate::demo::testing::demo_app;
use crate::model::AppModel;

const WINDOW: (f32, f32) = (1440.0, 3200.0);

pub fn app_of_the_boards(cx: &mut TestAppContext) -> Entity<AppModel> {
    let app = demo_app(cx);
    cx.update(|cx| {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        quiver_ui::install(cx, mode, backing, &Tokens::neutral(mode, backing));
    });
    app
}

pub fn show<V: Render>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Context<V>) -> V,
) -> (Entity<V>, &mut VisualTestContext) {
    let (view, window) = cx.add_window_view(|_, cx| build(cx));
    window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
    window.run_until_parked();
    (view, window)
}

pub fn is_shown(
    window: &mut VisualTestContext,
    selector: &str,
) -> bool {
    window.debug_bounds(kept(selector)).is_some()
}

pub fn click(
    window: &mut VisualTestContext,
    selector: &str,
) {
    let bounds = window.debug_bounds(kept(selector));
    let at = bounds.unwrap_or_else(|| panic!("{selector} is not on the page"));
    window.simulate_click(at.center(), Modifiers::none());
    window.run_until_parked();
}

pub fn point_at(
    window: &mut VisualTestContext,
    selector: &str,
) {
    let bounds = window.debug_bounds(kept(selector));
    let at = bounds.unwrap_or_else(|| panic!("{selector} is not on the page"));
    window.simulate_mouse_move(at.center(), None, Modifiers::none());
    window.run_until_parked();
}

fn kept(selector: &str) -> &'static str {
    Box::leak(selector.to_owned().into_boxed_str())
}
