#![allow(clippy::unwrap_used, clippy::expect_used)]

mod alerts;
mod button;
mod dialog_title;
mod fields;
mod fields_in_view;
mod flowing_text;
mod hosts;
mod input;
mod keyboard;
mod measures;
mod modals;
mod motion;
mod near_the_edge;
mod number_field;
mod one_line_fields;
mod photo;
mod popover_in_a_dialog;
mod presses;
mod rows_and_words;
mod scrolled_beside;
mod search_input;
mod select;
mod sidebar;
mod slider;
mod switch;
mod tabs;
mod tiles;
mod tooltip;

use gpui::{
    AppContext, Bounds, Entity, TestAppContext, VisualTestContext, WindowBounds, WindowOptions,
};
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};

pub fn open<V: gpui::Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce(&mut gpui::Window, &mut gpui::Context<V>) -> V + 'static,
) -> (Entity<V>, &mut VisualTestContext) {
    cx.update(|cx| {
        quiver_ui::install(
            cx,
            Mode::Light,
            Backing::Opaque,
            &Tokens::neutral(Mode::Light, Backing::Opaque),
        )
    });
    let slot: std::rc::Rc<std::cell::RefCell<Option<Entity<V>>>> = Default::default();
    let out = slot.clone();
    let window = cx.update(|cx| {
        let bounds = Bounds::maximized(None, cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        };
        let root = move |window: &mut gpui::Window, cx: &mut gpui::App| {
            let view = cx.new(|cx| build(window, cx));
            *out.borrow_mut() = Some(view.clone());
            quiver_ui::window_root(view, window, cx)
        };
        cx.open_window(options, root).unwrap()
    });
    let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
    vcx.run_until_parked();
    let view = slot.borrow_mut().take().expect("view built");
    (view, vcx)
}

pub fn centre(
    cx: &mut VisualTestContext,
    selector: &'static str,
) -> gpui::Point<gpui::Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("no element `{selector}` was rendered"))
        .center()
}

pub fn focus_first(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.focus_next());
    cx.run_until_parked();
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "no tab stop took focus"
    );
}

pub fn tap(
    cx: &mut VisualTestContext,
    key: &str,
) {
    cx.simulate_keystrokes(key);
    let keystroke = gpui::Keystroke::parse(key).expect("valid key");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
}
