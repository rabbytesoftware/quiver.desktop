use std::rc::Rc;

use gpui::prelude::*;
use gpui::{px, App, ClickEvent, Div, SharedString, Stateful, Window};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::theme_picker::controls::button_state::ButtonState;
use crate::theme_picker::look::{Look, BUTTON_SIDE, HOVER_FILL, ICON_INK, ICON_SIDE};

const DISABLED_OPACITY: f32 = 0.5;

#[derive(IntoElement)]
pub(crate) struct PickerButton {
    selector: &'static str,
    label: SharedString,
    icon: IconName,
    state: ButtonState,
    side: f32,
    press: Option<ClickFn>,
}

impl PickerButton {
    pub(crate) fn new(
        selector: &'static str,
        label: SharedString,
        icon: IconName,
        state: ButtonState,
    ) -> Self {
        Self {
            selector,
            label,
            icon,
            state,
            side: BUTTON_SIDE,
            press: None,
        }
    }

    pub(crate) fn side(
        mut self,
        side: f32,
    ) -> Self {
        self.side = side;
        self
    }

    pub(crate) fn on_press(
        mut self,
        press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.press = Some(Rc::new(press));
        self
    }

    fn dressed(
        &self,
        button: Stateful<Div>,
        look: &Look,
    ) -> Stateful<Div> {
        let icon = Icon::new(self.icon)
            .size(ICON_SIDE)
            .color(look.tone(ICON_INK).into());
        button
            .flex()
            .items_center()
            .justify_center()
            .size(px(self.side))
            .rounded(px(Radius::POPOVER))
            .child(icon)
            .child(probe(
                self.selector,
                Kind::Button,
                self.label.clone(),
                self.state == ButtonState::Ready,
                "",
            ))
    }
}

impl RenderOnce for PickerButton {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let look = Look::of(cx);
        let is_ready = self.state == ButtonState::Ready;
        let id = self.selector.into();
        let over = is_ready.then(|| PointerGlide::over(&id, Pace::CONTROL_HOVER, window, cx));
        let pressable = Pressable {
            id,
            enabled: is_ready,
            ring: FocusRing::around(look.palette().tint, Radius::POPOVER, 0.0),
            on_click: self.press.clone(),
        };
        let button = pressable.element(window, cx).occlude();
        let button = self.dressed(button, &look);
        let Some(over) = over else {
            return button.opacity(DISABLED_OPACITY).cursor_not_allowed();
        };
        let wash = over.wash(look.tone(HOVER_FILL).into());
        button.bg(wash).child(over.watcher())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{div, Context, Modifiers, TestAppContext, VisualTestContext};

    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::style::install::install;
    use crate::theme_picker::test_support::tap;

    struct Host {
        state: ButtonState,
        pressed: Rc<Cell<usize>>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let pressed = Rc::clone(&self.pressed);
            let button = PickerButton::new("probe", "Probe".into(), IconName::Plus, self.state);
            div().child(button.on_press(move |_, _, _| pressed.set(pressed.get() + 1)))
        }
    }

    fn presses(
        cx: &mut TestAppContext,
        state: ButtonState,
    ) -> (usize, f32) {
        let pressed = Rc::new(Cell::new(0));
        let heard = Rc::clone(&pressed);
        let (_, window): (_, &mut VisualTestContext) = cx.add_window_view(move |_, _| Host {
            state,
            pressed: heard,
        });
        let bounds = window.debug_bounds("probe").expect("a button");
        window.simulate_click(bounds.center(), Modifiers::none());
        window.update(|window, _| window.focus_next());
        for key in ["enter", "space"] {
            tap(key, window);
        }
        (pressed.get(), f32::from(bounds.size.width))
    }

    #[gpui::test]
    fn only_a_disabled_button_ignores_the_pointer_and_the_keys(cx: &mut TestAppContext) {
        cx.update(|cx| {
            install(
                cx,
                Mode::Light,
                Backing::Opaque,
                &Tokens::neutral(Mode::Light, Backing::Opaque),
            )
        });
        let cases = [(ButtonState::Ready, 3), (ButtonState::Disabled, 0)];
        for (state, expected) in cases {
            assert_eq!(presses(cx, state), (expected, 30.0), "{state:?}");
        }
    }
}
