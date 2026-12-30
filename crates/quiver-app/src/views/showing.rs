use gpui::{
    px, size, App, Context, Entity, Modifiers, MouseButton, Pixels, Point, Render, TestAppContext,
    VisualTestContext, Window,
};
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};
use quiver_ui::{MenuLine, MenuPlace, PickFn, SystemMenu};

use crate::demo::testing::demo_app;
use crate::model::AppModel;
use crate::views::menus;

const WINDOW: (f32, f32) = (1440.0, 3200.0);

pub async fn app_of_the_boards(cx: &mut TestAppContext) -> Entity<AppModel> {
    let app = demo_app(cx).await;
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

fn place_of(
    window: &mut VisualTestContext,
    selector: &'static str,
) -> Point<Pixels> {
    let bounds = window.debug_bounds(selector);
    let bounds = bounds.unwrap_or_else(|| panic!("{selector} is not on the page"));
    let at = bounds.center();
    let sight = window.update(|window, _| window.viewport_size());
    let is_in_sight = at.x < sight.width && at.y < sight.height && at.x.min(at.y) >= px(0.0);
    assert!(is_in_sight, "{selector} is outside the window: {at:?}");
    at
}

pub fn click(
    window: &mut VisualTestContext,
    selector: &str,
) {
    let selector = kept(selector);
    let (button, held) = (MouseButton::Left, Modifiers::none());
    let at = place_of(window, selector);
    window.simulate_mouse_down(at, button, held);
    let by_then = place_of(window, selector);
    window.simulate_mouse_up(by_then, button, held);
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
    menus::testing::right_click(kept(selector), window);
}

fn kept(selector: &str) -> &'static str {
    Box::leak(selector.to_owned().into_boxed_str())
}

#[cfg(test)]
mod tests {
    use gpui::prelude::*;
    use gpui::{div, MouseDownEvent};

    use super::*;

    const BUTTON: &str = "button";

    #[derive(Default)]
    struct MovesOnceItIsHeld {
        has_moved: bool,
        presses: usize,
    }

    impl MovesOnceItIsHeld {
        fn moves_as_soon_as_it_can(
            &self,
            cx: &mut Context<Self>,
        ) {
            cx.spawn(async move |view, cx| {
                view.update(cx, |view, cx| {
                    view.has_moved = true;
                    cx.notify();
                })
            })
            .detach();
        }
    }

    impl Render for MovesOnceItIsHeld {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let hold = cx.listener(|view, _: &MouseDownEvent, _, cx| {
                view.moves_as_soon_as_it_can(cx);
            });
            let button = div()
                .id(BUTTON)
                .debug_selector(|| BUTTON.into())
                .size(px(20.0))
                .on_mouse_down(MouseButton::Left, hold)
                .on_click(cx.listener(|view, _, _, _| view.presses += 1));
            let left = if self.has_moved { 200.0 } else { 0.0 };
            div().pl(px(left)).child(button)
        }
    }

    #[gpui::test]
    fn a_button_that_moves_under_the_press_is_clicked_all_the_same(cx: &mut TestAppContext) {
        let (view, window) = show(cx, |_| MovesOnceItIsHeld::default());
        click(window, BUTTON);
        let seen = view.read_with(window, |view, _| (view.has_moved, view.presses));
        assert_eq!(seen, (true, 1));
    }

    #[gpui::test]
    #[should_panic(expected = "button is outside the window")]
    fn a_press_outside_the_window_names_what_was_wanted(cx: &mut TestAppContext) {
        let (_, window) = show(cx, |_| MovesOnceItIsHeld::default());
        click(window, BUTTON);
        window.simulate_resize(size(px(100.0), px(100.0)));
        window.run_until_parked();
        click(window, BUTTON);
    }
}
