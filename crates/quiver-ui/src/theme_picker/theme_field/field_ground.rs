use std::sync::Arc;

use gpui::{App, Global, RenderImage, Rgba, Window};
use quiver_theme::Mode;

use crate::theme_picker::look::{Look, FIELD_SIDE, GROUND_DOT};
use crate::theme_picker::raster::{device_side, square};

const OFFSET: f32 = -23.0;
const STEP: f32 = 6.0;
const RADIUS: f32 = 1.0;

type Key = (Mode, u16);

#[derive(Debug, Default)]
pub(super) struct FieldGround {
    drawn: Vec<(Key, Arc<RenderImage>)>,
}

impl Global for FieldGround {}

impl FieldGround {
    pub(super) fn image(
        look: &Look,
        (window, cx): (&mut Window, &mut App),
    ) -> Option<Arc<RenderImage>> {
        let scale = window.scale_factor();
        let key = (look.mode(), device_side(FIELD_SIDE, scale));
        let cache = cx.default_global::<Self>();
        if let Some((_, image)) = cache.drawn.iter().find(|(kept, _)| *kept == key) {
            return Some(Arc::clone(image));
        }
        let tone = look.tone(GROUND_DOT);
        let image = square(key.1, |at| {
            shade(at.map(|length| length / scale), scale, tone)
        })?;
        cache.drawn.push((key, Arc::clone(&image)));
        Some(image)
    }
}

fn shade(
    at: [f32; 2],
    scale: f32,
    tone: Rgba,
) -> Rgba {
    let [x, y] = at.map(|length| (length - OFFSET).rem_euclid(STEP) - STEP / 2.0);
    let coverage = ((RADIUS - x.hypot(y)) * scale + 0.5).clamp(0.0, 1.0);
    Rgba {
        a: tone.a * coverage,
        ..tone
    }
}

#[cfg(test)]
mod tests {
    use gpui::{rgba, TestAppContext};
    use quiver_theme::gradient::{Backing, SpaceTheme};
    use quiver_theme::Tokens;

    use super::*;
    use crate::style::install::install;
    use crate::theme_picker::test_support::{open, Opened};

    #[test]
    fn a_dot_sits_every_six_pixels_from_four() {
        const CASES: &[([f32; 2], bool)] = &[
            ([4.0, 4.0], true),
            ([10.0, 16.0], true),
            ([340.0, 340.0], true),
            ([7.0, 7.0], false),
            ([1.0, 4.0], false),
        ];
        for &(at, inked) in CASES {
            let shown = shade(at, 1.0, rgba(0x0000_00ff));
            assert_eq!(shown.a > 0.9, inked, "{at:?}: {shown:?}");
        }
    }

    fn ground(editor: &mut Opened<'_>) -> Arc<RenderImage> {
        let look = editor.window.update(|_, cx| Look::of(cx));
        editor
            .window
            .update(|window, cx| FieldGround::image(&look, (window, cx)))
            .expect("a ground")
    }

    fn switch_to(
        editor: &mut Opened<'_>,
        mode: Mode,
    ) {
        editor.window.update(|_, cx| {
            install(
                cx,
                mode,
                Backing::Opaque,
                &Tokens::neutral(mode, Backing::Opaque),
            )
        });
        editor.settle();
    }

    fn light_then_dark(cx: &mut TestAppContext) -> Arc<RenderImage> {
        let mut editor = open(cx, SpaceTheme::default());
        switch_to(&mut editor, Mode::Light);
        let light = ground(&mut editor);
        switch_to(&mut editor, Mode::Dark);
        assert_ne!(ground(&mut editor), light, "another mode");
        light
    }

    #[gpui::test]
    fn the_ground_is_shaded_once_for_each_mode_across_editors(cx: &mut TestAppContext) {
        let light = light_then_dark(cx);
        let mut next = open(cx, SpaceTheme::default());
        switch_to(&mut next, Mode::Light);
        assert_eq!(ground(&mut next), light, "kept for the process");
    }
}
