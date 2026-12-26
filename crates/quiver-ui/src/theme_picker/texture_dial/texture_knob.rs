use std::sync::Arc;

use gpui::{Bounds, FocusHandle, Pixels, RenderImage};
use quiver_theme::gradient::{Backing, Texture};

use crate::motion::moment::Moment;
use crate::theme_picker::texture_dial::face_cache::FaceCache;
use crate::theme_picker::texture_dial::knob_gesture::KnobGesture;
use crate::theme_picker::texture_dial::swipe::Swipe;
use crate::theme_picker::texture_dial::tick_ring::TickRing;

const TRANSLUCENT_SIDE: f32 = 78.0;
const OPAQUE_SIDE: f32 = 65.0;

#[derive(Debug)]
pub(crate) struct TextureKnob {
    pub(super) gesture: KnobGesture,
    pub(super) swallows_click: bool,
    pub(super) swipe: Swipe,
    pub(super) faces: FaceCache,
    pub(super) ring: TickRing,
    pub(super) bounds: Bounds<Pixels>,
    pub(super) focus: FocusHandle,
}

impl TextureKnob {
    pub(crate) fn resting(
        texture: Texture,
        focus: FocusHandle,
    ) -> Self {
        Self {
            gesture: KnobGesture::default(),
            swallows_click: false,
            swipe: Swipe::default(),
            faces: FaceCache::default(),
            ring: TickRing::resting(texture.value()),
            bounds: Bounds::default(),
            focus,
        }
    }

    pub(crate) fn is_held(&self) -> bool {
        self.gesture == KnobGesture::Turning
    }

    pub(crate) fn follow(
        &mut self,
        texture: Texture,
        now: Moment,
    ) {
        self.ring.follow(texture.value(), now);
    }

    pub(crate) fn is_running(
        &self,
        now: Moment,
    ) -> bool {
        self.ring.is_running(now)
    }

    pub(crate) fn drawn(&self) -> impl Iterator<Item = Arc<RenderImage>> {
        self.faces.drawn()
    }
}

pub(super) fn knob_side(backing: Backing) -> f32 {
    if backing.is_see_through() {
        return TRANSLUCENT_SIDE;
    }
    OPAQUE_SIDE
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, MouseButton, Pixels, Point, TestAppContext};
    use quiver_theme::gradient::{SpaceTheme, TextureKind};

    use crate::theme_picker::test_support::{open, Opened};

    fn rim(
        editor: &mut Opened<'_>,
        step: u8,
    ) -> Point<Pixels> {
        let knob = editor.window.debug_bounds("theme-knob").expect("a knob");
        let angle = (f32::from(step) * 22.5 - 90.0).to_radians();
        let reach = f32::from(knob.size.width) / 2.0;
        knob.center() + point(px(angle.cos() * reach), px(angle.sin() * reach))
    }

    fn texture(editor: &Opened<'_>) -> (TextureKind, f64) {
        let texture = editor.theme().texture();
        (texture.kind(), texture.value())
    }

    #[gpui::test]
    fn a_click_cycles(cx: &mut TestAppContext) {
        let mut editor = open(cx, SpaceTheme::default());
        editor.click("theme-knob");
        assert_eq!(texture(&editor), (TextureKind::Sand, 0.625), "cycled");
        assert_eq!(editor.events().len(), 1, "told once");
    }

    #[gpui::test]
    fn dragging_the_handle_turns_once_per_notch(cx: &mut TestAppContext) {
        let mut editor = open(cx, SpaceTheme::default());
        let (top, right) = (rim(&mut editor, 0), rim(&mut editor, 4));
        editor.press(top, MouseButton::Left);
        editor.drag_to(right);
        editor.drag_to(right + point(px(0.0), px(1.0)));
        assert_eq!(texture(&editor), (TextureKind::Grain, 0.25), "turned");
        assert_eq!(editor.events().len(), 1, "one notch");
    }

    #[gpui::test]
    fn a_drag_release_does_not_cycle(cx: &mut TestAppContext) {
        let mut editor = open(cx, SpaceTheme::default());
        let (top, right) = (rim(&mut editor, 0), rim(&mut editor, 4));
        let middle = editor.center("theme-knob");
        editor.press(top, MouseButton::Left);
        editor.drag_to(right);
        editor.release(middle, MouseButton::Left);
        assert_eq!(texture(&editor), (TextureKind::Grain, 0.25), "kept");
    }
}
