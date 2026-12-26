use std::sync::Arc;

use gpui::prelude::*;
use gpui::{
    div, px, App, Context, Div, EventEmitter, FontWeight, RenderImage, SharedString, Window,
};
use quiver_theme::gradient::{Backing, SpaceTheme};

use crate::motion::moment::Moment;
use crate::theme_picker::look::{Look, FIELD_SIDE};
use crate::theme_picker::picker_event::PickerEvent;
use crate::theme_picker::picker_words::PickerWords;
use crate::theme_picker::strength_slider::opacity_wave::OpacityWave;
use crate::theme_picker::swatch_page::swatches::Swatches;
use crate::theme_picker::texture_dial::texture_knob::TextureKnob;
use crate::theme_picker::theme_field::dot_field::DotField;

const COLUMN_GAP: f32 = 24.0;
const PADDING_Y: f32 = 14.0;
const BLOCK_GAP: f32 = 18.0;
const LABEL_GAP: f32 = 8.0;
const LABEL_LINE: f32 = 16.0;
const LABEL_TEXT: f32 = 13.0;

pub struct ThemePicker {
    pub(crate) theme: SpaceTheme,
    pub(crate) backing: Backing,
    pub(crate) words: PickerWords,
    pub(crate) field: DotField,
    pub(crate) swatches: Swatches,
    pub(crate) wave: OpacityWave,
    pub(crate) knob: TextureKnob,
    pub(crate) unsaved: bool,
}

impl ThemePicker {
    pub fn new(
        theme: SpaceTheme,
        backing: Backing,
        words: PickerWords,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(Self::release).detach();
        Self {
            field: DotField::resting(theme.field().dots()),
            swatches: Swatches::on_the_first_page(),
            wave: OpacityWave::new(cx.focus_handle().tab_stop(true)),
            knob: TextureKnob::resting(theme.texture(), cx.focus_handle().tab_stop(true)),
            unsaved: false,
            theme,
            backing,
            words,
        }
    }

    pub fn theme(&self) -> &SpaceTheme {
        &self.theme
    }

    fn images(&self) -> Vec<Arc<RenderImage>> {
        self.swatches.drawn().chain(self.knob.drawn()).collect()
    }

    fn release(
        &mut self,
        cx: &mut App,
    ) {
        for image in self.images() {
            cx.drop_image(image, None);
        }
    }

    fn is_moving(
        &self,
        cx: &App,
    ) -> bool {
        let now = Moment::of(cx);
        self.field.is_running(now) || self.swatches.is_running(now) || self.knob.is_running(now)
    }
}

impl EventEmitter<PickerEvent> for ThemePicker {}

impl Render for ThemePicker {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.is_moving(cx) {
            window.request_animation_frame();
        }
        let look = Look::of(cx);
        let words = self.words.clone();
        let field = self.field_view(&look, (window, cx));
        let presets = block(words.presets, self.swatch_row(&look, (window, cx)));
        let strength = block(words.strength, self.wave_view(&look, (window, cx)));
        let texture = block(words.texture, self.knob_view(&look, (window, cx)));
        let controls = div()
            .flex()
            .flex_none()
            .flex_col()
            .w(px(FIELD_SIDE))
            .gap(px(BLOCK_GAP))
            .children([presets, strength, texture]);
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(px(COLUMN_GAP))
            .py(px(PADDING_Y))
            .child(field)
            .child(controls)
    }
}

fn block(
    label: SharedString,
    control: Div,
) -> Div {
    let label = div()
        .text_size(px(LABEL_TEXT))
        .line_height(px(LABEL_LINE))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label);
    div()
        .flex()
        .flex_col()
        .gap(px(LABEL_GAP))
        .child(label)
        .child(div().flex().child(control))
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, MouseButton, TestAppContext};
    use quiver_theme::Mode;

    use super::*;
    use crate::theme_picker::test_support::{dots, open};

    const RED: [u8; 3] = [253, 99, 101];

    #[gpui::test]
    fn a_click_on_an_empty_field_places_the_primary(cx: &mut TestAppContext) {
        let mut editor = open(cx, SpaceTheme::default());
        let at = editor.in_field(300.0, 171.0);
        editor.click_at(at);
        assert_eq!(editor.colors(), [RED], "one dot");
        let changed = PickerEvent::Changed(editor.theme());
        assert_eq!(editor.events(), [changed], "told once");
        assert_eq!(editor.center("theme-primary"), at, "drawn there");
    }

    #[gpui::test]
    fn dragging_the_primary_stops_at_the_circle(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(1));
        let (from, past) = (
            editor.center("theme-primary"),
            editor.in_field(600.0, 171.0),
        );
        editor.press(from, MouseButton::Left);
        editor.drag_to(past);
        assert_eq!(editor.primary(), Some((342.0, 171.0)), "on the rim");
        let rim = editor.in_field(342.0, 171.0);
        assert_eq!(editor.center("theme-primary"), rim, "follows at once");
        editor.release(past, MouseButton::Left);
        let moved = editor.theme();
        let shown = PickerEvent::Previewed(moved.clone());
        let kept = PickerEvent::Changed(moved);
        assert_eq!(editor.events(), [shown, kept], "one move");
    }

    #[gpui::test]
    fn the_other_dots_follow_a_drag_at_once_and_a_click_on_a_spring(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(2));
        let (from, below) = (
            editor.center("theme-primary"),
            editor.in_field(171.0, 300.0),
        );
        editor.press(from, MouseButton::Left);
        editor.drag_to(below);
        let opposite = editor.in_field(171.0, 42.0);
        assert_eq!(editor.center("theme-dot-1"), opposite, "dragged");
        editor.release(below, MouseButton::Left);
        let left = editor.in_field(42.0, 171.0);
        editor.window.simulate_click(left, Modifiers::none());
        assert_eq!(editor.center("theme-dot-1"), opposite, "not there yet");
        editor.settle();
        let right = editor.in_field(300.0, 171.0);
        assert_eq!(editor.center("theme-dot-1"), right, "arrived");
    }

    #[gpui::test]
    fn a_drag_release_is_not_also_a_click(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(1));
        let beside = editor.in_field(310.0, 171.0);
        editor.press(beside, MouseButton::Left);
        editor.release(beside, MouseButton::Left);
        assert_eq!(editor.events(), [], "a press on the primary is a drag");
        let empty = editor.in_field(100.0, 171.0);
        editor.press(empty, MouseButton::Left);
        editor.release(empty, MouseButton::Left);
        assert_eq!(editor.events().len(), 1, "the next click places");
    }

    #[gpui::test]
    fn only_the_primary_can_be_dragged(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(2));
        let (other, down) = (editor.center("theme-dot-1"), editor.in_field(171.0, 250.0));
        editor.press(other, MouseButton::Left);
        editor.drag_to(down);
        assert_eq!(editor.events(), [], "no drag");
        editor.release(down, MouseButton::Left);
        assert_eq!(editor.primary(), Some((171.0, 250.0)), "a click");
    }

    #[gpui::test]
    fn right_clicking_the_primary_removes_it(cx: &mut TestAppContext) {
        let mut editor = open(cx, dots(2));
        let other = editor.center("theme-dot-1");
        editor.press(other, MouseButton::Right);
        editor.release(other, MouseButton::Right);
        assert_eq!(editor.events(), [], "only the primary listens");
        let primary = editor.center("theme-primary");
        editor.press(primary, MouseButton::Right);
        editor.release(primary, MouseButton::Right);
        assert_eq!(editor.primary(), Some((42.0, 171.0)), "the second leads");
        assert_eq!(editor.colors().len(), 1, "one left");
        assert_eq!(editor.center("theme-primary"), other, "where it was");
    }

    #[gpui::test]
    fn the_scheme_buttons_ask_for_a_mode(cx: &mut TestAppContext) {
        const CASES: &[(&str, Option<Mode>)] = &[
            ("theme-scheme-dark", Some(Mode::Dark)),
            ("theme-scheme-light", Some(Mode::Light)),
            ("theme-scheme-auto", None),
        ];
        let mut editor = open(cx, SpaceTheme::default());
        for &(selector, mode) in CASES {
            editor.click(selector);
            assert_eq!(editor.events(), [PickerEvent::Scheme(mode)], "{selector}");
        }
        assert!(editor.colors().is_empty(), "the field did not hear them");
    }

    #[gpui::test]
    fn add_remove_and_harmony_follow_the_colour_count(cx: &mut TestAppContext) {
        const BUTTONS: [&str; 3] = ["theme-add", "theme-remove", "theme-harmony"];
        let mut editor = open(cx, SpaceTheme::default());
        for button in BUTTONS {
            editor.click(button);
        }
        assert_eq!(editor.events(), [], "nothing without colours");
        let right = editor.in_field(300.0, 171.0);
        editor.click_at(right);
        editor.click("theme-add");
        editor.click("theme-add");
        assert_eq!(editor.colors().len(), 3, "added");
        editor.events();
        editor.click("theme-add");
        assert_eq!(editor.events(), [], "full");
        editor.click("theme-harmony");
        assert_eq!(editor.events().len(), 1, "cycled");
        editor.click("theme-remove");
        editor.click("theme-remove");
        editor.events();
        editor.click("theme-harmony");
        assert_eq!(editor.events(), [], "one colour has no harmony");
    }

    #[gpui::test]
    fn the_second_page_s_first_swatch_gives_three_dots(cx: &mut TestAppContext) {
        const THREE: [[u8; 3]; 3] = [[242, 234, 228], [237, 242, 221], [242, 222, 230]];
        let mut editor = open(cx, SpaceTheme::default());
        editor.click("theme-page-right");
        editor.click("theme-swatch-1-0");
        assert_eq!(editor.colors(), THREE, "the preset");
        assert_eq!(editor.events().len(), 1, "the page turn said nothing");
    }

    #[gpui::test]
    fn the_page_carets_stop_at_both_ends(cx: &mut TestAppContext) {
        let mut editor = open(cx, SpaceTheme::default());
        let first = editor.center("theme-swatch-0-0");
        editor.click("theme-page-left");
        assert_eq!(editor.center("theme-swatch-0-0"), first, "at the start");
        (0..9).for_each(|_| editor.click("theme-page-right"));
        assert_eq!(editor.center("theme-swatch-6-0"), first, "the last page");
        editor.click("theme-page-left");
        assert_eq!(editor.center("theme-swatch-5-0"), first, "no overshoot");
    }

    #[gpui::test]
    fn every_control_that_can_be_used_is_a_stop_for_the_keyboard(cx: &mut TestAppContext) {
        const SCHEMES: usize = 3;
        const FIELD_BUTTONS: usize = 2;
        const SWATCHES: usize = 9;
        const NEXT_PAGE: usize = 1;
        const SLIDER_AND_KNOB: usize = 2;
        let editor = open(cx, dots(1));
        let mut stops = Vec::new();
        loop {
            let stop = editor.window.update(|window, cx| {
                window.focus_next();
                window.focused(cx).unwrap()
            });
            if stops.contains(&stop) {
                break;
            }
            stops.push(stop);
        }
        let expected = SCHEMES + FIELD_BUTTONS + SWATCHES + NEXT_PAGE + SLIDER_AND_KNOB;
        assert_eq!(stops.len(), expected);
    }
}
