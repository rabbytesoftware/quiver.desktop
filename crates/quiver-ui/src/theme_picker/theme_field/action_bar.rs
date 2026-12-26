use gpui::{div, px, Context, Div, ParentElement, Styled};

use crate::theme_picker::controls::picker_button::PickerButton;
use crate::theme_picker::look::BUTTON_GAP;
use crate::theme_picker::picker::ThemePicker;
use crate::theme_picker::picker_words::PickerWords;
use crate::theme_picker::theme_field::color_action::ColorAction;

const BOTTOM: f32 = 12.0;

pub(super) fn action_bar(
    colors: usize,
    words: &PickerWords,
    cx: &mut Context<ThemePicker>,
) -> Div {
    let buttons = ColorAction::ALL.map(|action| button(action, colors, words, cx));
    div()
        .absolute()
        .bottom(px(BOTTOM))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .gap(px(BUTTON_GAP))
        .children(buttons)
}

fn button(
    action: ColorAction,
    colors: usize,
    words: &PickerWords,
    cx: &mut Context<ThemePicker>,
) -> PickerButton {
    let (selector, icon) = action.face();
    PickerButton::new(selector, action.label(words), icon, action.state(colors))
        .on_press(cx.listener(move |picker, _, _, cx| picker.edit(|theme| action.apply(theme), cx)))
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use crate::theme_picker::test_support::{dots, open};

    #[gpui::test]
    fn the_row_sits_twelve_above_the_field_s_foot(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(1));
        let field = editor.window.debug_bounds("theme-field").expect("a field");
        let add = editor.window.debug_bounds("theme-add").expect("add");
        let gap = f32::from(field.bottom() - add.bottom());
        assert!((gap - 12.0).abs() < 0.5, "{gap}");
        let remove = editor.center("theme-remove");
        let across = f32::from(remove.x - field.center().x);
        assert!(across.abs() < 0.5, "centred: {across}");
    }
    #[gpui::test]
    fn the_keyboard_stays_at_a_button_that_is_pressed_to_its_limit(cx: &mut TestAppContext) {
        for (colors, stop, button, next) in [
            (2, 4, "theme-add-focused", "theme-remove-focused"),
            (1, 5, "theme-remove-focused", "theme-swatch-0-0-focused"),
        ] {
            let mut editor = open(cx, dots(colors));
            editor.walk_to(stop);
            assert!(editor.has_reached(button), "{button}");
            assert!(!editor.has_reached(next), "{next}");
            editor.tap("enter");
            editor.settle();
            editor.walk_to(1);
            assert!(editor.has_reached(next), "{next}");
        }
    }
}
