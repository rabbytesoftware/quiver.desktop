use gpui::{Context, Keystroke};
use quiver_theme::gradient::Turn;

use crate::theme_picker::controls::unchorded::unchorded;
use crate::theme_picker::picker::ThemePicker;

impl ThemePicker {
    pub(super) fn key_knob(
        &mut self,
        stroke: &Keystroke,
        cx: &mut Context<Self>,
    ) {
        let Some(key) = unchorded(stroke) else {
            return;
        };
        match key {
            "right" | "up" => self.turn_a_notch(Turn::Next, cx),
            "left" | "down" => self.turn_a_notch(Turn::Previous, cx),
            "enter" | "space" => self.cycle_texture(Turn::Next, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn turn_a_notch(
        &mut self,
        turn: Turn,
        cx: &mut Context<Self>,
    ) {
        self.edit(|theme| theme.texture_mut().turn_a_notch(turn), cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_theme::gradient::{SpaceTheme, TextureKind};

    use crate::theme_picker::test_support::open;

    #[gpui::test]
    fn the_knob_takes_the_arrows_and_a_press(cx: &mut TestAppContext) {
        let editor = open(cx, SpaceTheme::default());
        let focus = editor
            .picker
            .read_with(editor.window, |picker, _| picker.knob.focus.clone());
        editor.window.update(|window, _| window.focus(&focus));
        for (keys, kind, value) in [
            ("right", TextureKind::Grain, 0.0625),
            ("up", TextureKind::Grain, 0.125),
            ("left down", TextureKind::Grain, 0.0),
            ("enter", TextureKind::Sand, 0.625),
            ("ctrl-right", TextureKind::Sand, 0.625),
            ("space", TextureKind::Denim, 0.625),
        ] {
            editor.window.simulate_keystrokes(keys);
            let texture = editor.theme().texture();
            assert_eq!((texture.kind(), texture.value()), (kind, value), "{keys}");
        }
    }
}
