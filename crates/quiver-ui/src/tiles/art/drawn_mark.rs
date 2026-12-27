use gpui::prelude::*;
use gpui::{div, px, white, Div, SharedString};
use quiver_theme::{DrawnTone, Tint};

use crate::pictures::photo::Photo;
use crate::style::palette::hsla;
use crate::tiles::art::art_text;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DrawnMark {
    pub left: f32,
    pub top: f32,
    pub side: f32,
    pub radius: f32,
    pub text: f32,
    pub tracking: f32,
    pub opacity: f32,
}

pub(crate) fn between(
    from: f32,
    to: f32,
    share: f32,
) -> f32 {
    from + (to - from) * share
}

impl DrawnMark {
    pub fn square(
        self,
        (letter, tint): (&SharedString, Tint),
        icon: Option<Photo>,
    ) -> Div {
        let ink = hsla(DrawnTone::LETTER.of(tint));
        let letter = art_text::letter(letter.clone(), self.text, self.tracking, ink);
        let drawn = div()
            .size_full()
            .rounded(px(self.radius))
            .flex()
            .items_center()
            .justify_center()
            .bg(white().opacity(self.opacity))
            .child(letter);
        let square = div().absolute().size(px(self.side));
        match icon {
            Some(icon) => square.child(icon.radius(self.radius).stand_in(drawn)),
            None => square.child(drawn),
        }
    }

    pub fn placed(
        self,
        letter: (&SharedString, Tint),
        icon: Option<Photo>,
    ) -> Div {
        let square = self.square(letter, icon);
        square
            .debug_selector(|| "drawn-mark".into())
            .left(px(self.left))
            .top(px(self.top))
    }

    pub fn towards(
        self,
        other: Self,
        share: f32,
    ) -> Self {
        Self {
            left: between(self.left, other.left, share),
            top: between(self.top, other.top, share),
            side: between(self.side, other.side, share),
            radius: between(self.radius, other.radius, share),
            text: between(self.text, other.text, share).round(),
            tracking: between(self.tracking, other.tracking, share),
            opacity: between(self.opacity, other.opacity, share),
        }
    }
}
