use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, Animation, AnimationExt, App, Div, ElementId, Hsla, Window};

use crate::spinners::dot_grid::{dot_grid, dots_from_bits, Dots};
use crate::spinners::flicker_spinner::FlickerSpinner;
use crate::spinners::glyph_dots::{running_dots, ARROW_UP, BANG, RUN_PERIOD};
use crate::spinners::glyph_kind::GlyphKind;

const SIZE: f32 = 16.0;

#[derive(IntoElement)]
pub struct StatusGlyph {
    id: ElementId,
    kind: GlyphKind,
    size: f32,
    color: Option<Hsla>,
}

impl StatusGlyph {
    pub fn new(
        id: impl Into<ElementId>,
        kind: GlyphKind,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            size: SIZE,
            color: None,
        }
    }

    pub fn size(
        mut self,
        size: f32,
    ) -> Self {
        self.size = size;
        self
    }

    pub fn color(
        mut self,
        color: Hsla,
    ) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for StatusGlyph {
    fn render(
        self,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let (size, color) = (self.size, self.color);
        match self.kind {
            GlyphKind::Busy => FlickerSpinner::new(self.id)
                .size(size)
                .when_some(color, |spinner, color| spinner.color(color))
                .into_any_element(),
            GlyphKind::NeedsAttention => {
                still(dots_from_bits(&BANG), size, color).into_any_element()
            }
            GlyphKind::UpdateAvailable => {
                still(dots_from_bits(&ARROW_UP), size, color).into_any_element()
            }
            GlyphKind::Running => still(running_dots(0.0), size, color)
                .with_animation(
                    self.id,
                    Animation::new(Duration::from_secs_f32(RUN_PERIOD)).repeat(),
                    move |_, shown| still(running_dots(shown * RUN_PERIOD), size, color),
                )
                .into_any_element(),
        }
    }
}

fn still(
    dots: Dots,
    size: f32,
    color: Option<Hsla>,
) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .child(dot_grid(dots, size, color))
}
