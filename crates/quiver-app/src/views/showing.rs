use gpui::{
    px, size, App, Context, Entity, Modifiers, MouseButton, MouseDownEvent, Render, TestAppContext,
    VisualTestContext, Window,
};
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};
use quiver_ui::{MenuLine, MenuPlace, PickFn, SystemMenu};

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
    show_in_window(cx, |_, cx| build(cx))
}

pub fn show_in_window<V: Render>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
) -> (Entity<V>, &mut VisualTestContext) {
    let (view, window) = cx.add_window_view(build);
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

pub struct PicksFromTheMenu(pub &'static str);

impl SystemMenu for PicksFromTheMenu {
    fn open(
        &self,
        _: MenuPlace,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let wanted = MenuLine::item(self.0);
        let read = MenuLine::read_down(&lines);
        let index = read.iter().position(|line| **line == wanted);
        let index = index.unwrap_or_else(|| panic!("{} is not among {lines:?}", self.0));
        on_pick(Some(index), window, cx);
    }
}

pub fn right_click(
    window: &mut VisualTestContext,
    selector: &str,
) {
    let bounds = window.debug_bounds(kept(selector));
    let at = bounds.unwrap_or_else(|| panic!("{selector} is not on the page"));
    window.simulate_event(MouseDownEvent {
        button: MouseButton::Right,
        position: at.center(),
        click_count: 1,
        ..MouseDownEvent::default()
    });
    window.run_until_parked();
}

fn kept(selector: &str) -> &'static str {
    Box::leak(selector.to_owned().into_boxed_str())
}
