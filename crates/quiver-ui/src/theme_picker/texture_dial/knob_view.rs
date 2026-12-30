use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, Context, Div, FocusHandle, InteractiveElement, KeyDownEvent, MouseButton,
    MouseUpEvent, ParentElement, Styled, Window,
};

use crate::motion::moment::Moment;
use crate::style::focus::FocusableExt;
use crate::style::focus_ring::FocusRing;
use crate::style::reveal::revealed;
use crate::theme_picker::controls::drag_probe::drag_probe;
use crate::theme_picker::look::{narrow, Look};
use crate::theme_picker::picker::ThemePicker;
use crate::theme_picker::texture_dial::knob_dial::{disc, face, ticks};
use crate::theme_picker::texture_dial::knob_handle::handle;
use crate::theme_picker::texture_dial::texture_knob::knob_side;

const KNOB: &str = "theme-knob";
const MARGIN_X: f32 = 10.0;
const MARGIN_Y: f32 = 4.0;
const FAINTEST: f64 = 0.5;

impl ThemePicker {
    pub(crate) fn knob_view(
        &mut self,
        look: &Look,
        (window, cx): (&mut Window, &mut Context<Self>),
    ) -> Div {
        let side = knob_side(self.backing);
        let texture = self.theme.texture();
        let image = self
            .knob
            .faces
            .face((texture.kind(), side), window.scale_factor());
        let opacity = narrow(texture.kind().alpha() * texture.value().max(FAINTEST));
        let now = Moment::of(cx);
        let ring = self.knob.focus.is_focused(window).then(|| {
            let shown = revealed(&KNOB.into(), window, cx);
            let ring = FocusRing::around(look.palette().tint, side / 2.0, 0.0);
            ring.element().child(shown)
        });
        let knob = surface(side, &self.knob.focus, cx)
            .children(ring)
            .children(ticks(look, side, self.knob.ring.shown(now)))
            .when_some(image, |knob, image| knob.child(face(image, side, opacity)))
            .child(disc(look, side))
            .child(handle(look, (side, narrow(texture.value())), cx));
        div()
            .flex_none()
            .mx(px(MARGIN_X))
            .my(px(MARGIN_Y))
            .child(knob)
    }
}

fn surface(
    side: f32,
    focus: &FocusHandle,
    cx: &mut Context<ThemePicker>,
) -> Div {
    let probe = drag_probe(
        cx.entity().downgrade(),
        |picker: &mut ThemePicker, bounds| picker.knob.bounds = bounds,
        ThemePicker::turn_handle,
    );
    let press = cx.listener(|picker: &mut ThemePicker, _, _, _| picker.press_knob());
    let release = cx.listener(|picker: &mut ThemePicker, event: &MouseUpEvent, _, cx| {
        picker.release_knob(event.position, cx);
    });
    let outside = cx.listener(|picker: &mut ThemePicker, event: &MouseUpEvent, _, cx| {
        picker.release_knob(event.position, cx);
    });
    let swipe = cx.listener(|picker: &mut ThemePicker, event, window, cx| {
        picker.swipe_knob(event, window, cx);
    });
    let key = cx.listener(|picker: &mut ThemePicker, event: &KeyDownEvent, _, cx| {
        picker.key_knob(&event.keystroke, cx);
    });
    div()
        .relative()
        .track_focus(focus)
        .no_pointer_focus()
        .on_key_down(key)
        .size(px(side))
        .debug_selector(|| KNOB.into())
        .on_mouse_down(MouseButton::Left, press)
        .on_mouse_up(MouseButton::Left, release)
        .on_mouse_up_out(MouseButton::Left, outside)
        .on_scroll_wheel(swipe)
        .child(probe)
}

#[cfg(test)]
mod tests {
    use gpui::{px, size, TestAppContext};
    use quiver_theme::gradient::Backing;

    use crate::theme_picker::test_support::{dots, open_over};

    #[gpui::test]
    fn a_see_through_window_has_the_larger_knob(cx: &mut TestAppContext) {
        for (backing, side) in [(Backing::Opaque, 65.0), (Backing::Translucent, 78.0)] {
            let editor = open_over(cx, dots(1), backing);
            let knob = editor.window.debug_bounds("theme-knob").expect("a knob");
            assert_eq!(knob.size, size(px(side), px(side)), "{backing:?}");
        }
    }
}
