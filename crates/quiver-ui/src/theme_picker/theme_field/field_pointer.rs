use gpui::{Context, MouseMoveEvent, Pixels, Point};

use crate::theme_picker::picker::ThemePicker;
use crate::theme_picker::theme_field::field_gesture::FieldGesture;

impl ThemePicker {
    pub(super) fn press_field(&mut self) {
        self.field.gesture = FieldGesture::Pressed;
    }

    pub(super) fn grab(
        &mut self,
        dot: usize,
    ) {
        self.field.gesture = FieldGesture::Dragging(dot);
    }

    pub(super) fn let_go(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.field.gesture = FieldGesture::Idle;
        self.commit(cx);
    }

    pub(super) fn release_field(
        &mut self,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if std::mem::take(&mut self.field.gesture) != FieldGesture::Pressed {
            return self.commit(cx);
        }
        let spot = self.field.spot(at);
        self.edit(|theme| theme.field_mut().place(spot), cx);
    }

    pub(super) fn drag_dot(
        &mut self,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        let FieldGesture::Dragging(dot) = self.field.gesture else {
            return;
        };
        let spot = self.field.spot(event.position);
        self.edit(|theme| theme.field_mut().drag(dot, spot), cx);
    }

    pub(super) fn remove_primary(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.field.travel.lift_primary();
        self.edit(|theme| theme.field_mut().remove_primary(), cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, MouseButton, TestAppContext};

    use crate::theme_picker::test_support::{dots, open};

    #[gpui::test]
    fn in_free_mode_the_second_dot_is_dragged_on_its_own(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(2));
        editor.click("theme-harmony");
        editor.click("theme-harmony");
        let before = editor.colors();
        let (from, to) = (editor.center("theme-dot-1"), editor.in_field(100.0, 260.0));
        editor.press(from, MouseButton::Left);
        editor.drag_to(to);
        editor.release(to, MouseButton::Left);
        let after = editor.colors();
        assert_eq!(after[0], before[0], "the first stays");
        assert_ne!(after[1], before[1], "the second moved");
    }

    #[gpui::test]
    fn a_press_released_outside_the_field_is_forgotten(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(1));
        let (inside, outside) = (editor.in_field(60.0, 60.0), point(px(900.0), px(60.0)));
        editor.press(inside, MouseButton::Left);
        editor.release(outside, MouseButton::Left);
        editor.release(inside, MouseButton::Left);
        assert_eq!(editor.events(), [], "no click");
    }
}
