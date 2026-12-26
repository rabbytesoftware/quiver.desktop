use std::time::Duration;

use gpui::prelude::*;
use gpui::{px, App, ElementId, FocusHandle, Hsla, SharedString, Window};

use crate::inspect::{probe, Kind};
use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::pressable::{ClickFn, Pressable};

const FROM_THE_RIGHT: f32 = 12.0;
const PADDING: f32 = 2.0;
const RADIUS: f32 = 4.0;
const GLYPH: f32 = 14.0;
const RESTING_INK: f32 = 0.5;
const HOVER: Pace = Pace {
    span: Duration::from_millis(150),
    curve: Easing::Bezier(CubicBezier::DEFAULT),
};

#[derive(IntoElement)]
pub(super) struct Close {
    id: SharedString,
    label: SharedString,
    act: ClickFn,
    focus: FocusHandle,
    from_the_top: f32,
}

impl Close {
    pub const CLEARANCE: f32 = 24.0;
    pub const SIDE: f32 = GLYPH + 2.0 * PADDING;

    pub fn new(
        id: SharedString,
        label: SharedString,
        focus: FocusHandle,
        act: ClickFn,
        from_the_top: f32,
    ) -> Self {
        Self {
            id,
            label,
            act,
            focus,
            from_the_top,
        }
    }
}

fn ink(
    palette: &Palette,
    level: f32,
) -> Hsla {
    let strength = RESTING_INK + (1.0 - RESTING_INK) * level;
    palette.card.blend(palette.foreground.opacity(strength))
}

impl RenderOnce for Close {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let id = ElementId::from(self.id.clone());
        let hovered = window.use_keyed_state(child_id(&id, "hovered"), cx, |_, _| false);
        let wanted = f32::from(u8::from(*hovered.read(cx)));
        let level = glided(child_id(&id, "hover"), wanted, HOVER, window, cx);
        let pressable = Pressable {
            id,
            enabled: true,
            ring: FocusRing::around(palette.tint, RADIUS, 0.0),
            on_click: Some(self.act),
        };
        let (element, ring) = pressable.apart_through(&self.focus, window, cx);
        element
            .children(ring)
            .absolute()
            .top(px(self.from_the_top))
            .right(px(FROM_THE_RIGHT))
            .p(px(PADDING))
            .rounded(px(RADIUS))
            .bg(palette.soft_strong.opacity(level))
            .occlude()
            .on_hover(move |is_over, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *is_over;
                    cx.notify();
                });
            })
            .child(
                Icon::new(IconName::X)
                    .size(GLYPH)
                    .color(ink(&palette, level)),
            )
            .child(probe(self.id, Kind::Button, self.label, true, ""))
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    #[test]
    fn the_x_goes_from_half_to_its_whole_ink_and_is_never_see_through() {
        for mode in [Mode::Light, Mode::Dark] {
            for backing in [Backing::Opaque, Backing::Translucent, Backing::Untinted] {
                let palette = Palette::of(&Tokens::neutral(mode, backing));
                let [resting, hovered] = [0.0, 1.0].map(|level| ink(&palette, level));
                assert_eq!(hovered, palette.foreground, "{mode:?} {backing:?}");
                assert_eq!(resting.a, 1.0, "{mode:?} {backing:?}");
                assert_ne!(resting, hovered, "{mode:?} {backing:?}");
            }
        }
    }
}
