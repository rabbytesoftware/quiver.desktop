use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, App, ClickEvent, Div, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window,
};
use quiver_theme::Radius;

use crate::inspect::{probe, Kind};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::theme_picker::controls::button_state::ButtonState;
use crate::theme_picker::look::{Look, BUTTON_SIDE, HOVER_FILL, ICON_INK, ICON_SIDE};

const DISABLED_OPACITY: f32 = 0.5;

type Press = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub(crate) struct PickerButton {
    selector: &'static str,
    label: SharedString,
    icon: IconName,
    state: ButtonState,
    side: f32,
    press: Option<Press>,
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
        self.press = Some(Box::new(press));
        self
    }

    fn face(
        &self,
        look: &Look,
    ) -> Div {
        let icon = Icon::new(self.icon)
            .size(ICON_SIDE)
            .color(look.tone(ICON_INK).into());
        let selector = self.selector;
        div()
            .flex()
            .relative()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.side))
            .rounded(px(Radius::POPOVER))
            .debug_selector(move || selector.into())
            .child(icon)
            .child(probe(
                selector,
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
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let look = Look::of(cx);
        let face = self.face(&look);
        match self.state {
            ButtonState::Disabled => face
                .opacity(DISABLED_OPACITY)
                .cursor_not_allowed()
                .id(self.selector)
                .occlude(),
            ButtonState::Ready => {
                let hover = look.tone(HOVER_FILL);
                let button = face
                    .id(self.selector)
                    .cursor_pointer()
                    .occlude()
                    .hover(move |style| style.bg(hover));
                button.when_some(self.press, |button, press| button.on_click(press))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};

    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;
    use crate::style::install::install;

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
        (pressed.get(), f32::from(bounds.size.width))
    }

    #[gpui::test]
    fn only_a_disabled_button_ignores_a_press(cx: &mut TestAppContext) {
        cx.update(|cx| {
            install(
                cx,
                Mode::Light,
                Backing::Opaque,
                &Tokens::neutral(Mode::Light, Backing::Opaque),
            )
        });
        let cases = [(ButtonState::Ready, 1), (ButtonState::Disabled, 0)];
        for (state, expected) in cases {
            assert_eq!(presses(cx, state), (expected, 30.0), "{state:?}");
        }
    }
}
