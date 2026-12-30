use gpui::prelude::*;
use gpui::{div, px, Context, Div, SharedString};
use quiver_theme::Mode;

use crate::pictures::icon_name::IconName;
use crate::theme_picker::controls::button_state::ButtonState;
use crate::theme_picker::controls::picker_button::PickerButton;
use crate::theme_picker::look::BUTTON_GAP;
use crate::theme_picker::picker::ThemePicker;
use crate::theme_picker::picker_event::PickerEvent;
use crate::theme_picker::picker_words::PickerWords;

const TOP: f32 = 15.0;

type Choice = (Option<Mode>, &'static str, SharedString, IconName);

fn choices(words: &PickerWords) -> [Choice; 3] {
    let system = words.follow_system.clone();
    let (light, dark) = (words.light.clone(), words.dark.clone());
    [
        (None, "theme-scheme-auto", system, IconName::CircleHalf),
        (
            Some(Mode::Light),
            "theme-scheme-light",
            light,
            IconName::Sun,
        ),
        (Some(Mode::Dark), "theme-scheme-dark", dark, IconName::Moon),
    ]
}

pub(super) fn scheme_bar(
    words: &PickerWords,
    cx: &mut Context<ThemePicker>,
) -> Div {
    let buttons = choices(words).map(|choice| button(choice, cx));
    let row = div().flex().gap(px(BUTTON_GAP)).occlude().children(buttons);
    div()
        .absolute()
        .top(px(TOP))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(row)
}

fn button(
    (scheme, selector, label, icon): Choice,
    cx: &mut Context<ThemePicker>,
) -> PickerButton {
    PickerButton::new(selector, label, icon, ButtonState::Ready)
        .on_press(cx.listener(move |_, _, _, cx| cx.emit(PickerEvent::Scheme(scheme))))
}
