use gpui::prelude::*;
use gpui::{
    div, linear_color_stop, linear_gradient, px, white, App, FontWeight, SharedString, Window,
};
use quiver_theme::{FontFamily, Oklch, Radius};

use crate::pictures::photo::Photo;
use crate::style::palette::hsla;

const SIZE: f32 = 20.0;
const GRADIENT_ANGLE: f32 = 160.0;
const LARGE_FROM: f32 = 40.0;
const LARGE_LETTER: f32 = 20.0;
const LETTER_SHARE: f32 = 0.56;

#[derive(Debug, Clone, PartialEq, IntoElement)]
pub struct ArrowIcon {
    letter: SharedString,
    hue: f32,
    picture: Option<SharedString>,
    size: f32,
    radius: f32,
}

impl ArrowIcon {
    pub fn new(
        letter: impl Into<SharedString>,
        hue: f32,
    ) -> Self {
        Self {
            letter: letter.into(),
            hue,
            picture: None,
            size: SIZE,
            radius: Radius::CONTROL,
        }
    }

    pub fn picture(
        mut self,
        url: Option<SharedString>,
    ) -> Self {
        self.picture = url.filter(|url| !url.is_empty());
        self
    }

    pub fn size(
        mut self,
        size: f32,
    ) -> Self {
        self.size = size;
        self
    }

    pub fn radius(
        mut self,
        radius: f32,
    ) -> Self {
        self.radius = radius;
        self
    }

    fn letter_size(&self) -> f32 {
        if self.size >= LARGE_FROM {
            return LARGE_LETTER;
        }
        (self.size * LETTER_SHARE).round()
    }

    fn drawn(&self) -> impl IntoElement {
        let text = px(self.letter_size());
        let [top, bottom] = [(0.62, 0.17), (0.46, 0.15)]
            .map(|(lightness, chroma)| hsla(Oklch::new(lightness, chroma, self.hue).to_color()));
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(self.radius))
            .bg(linear_gradient(
                GRADIENT_ANGLE,
                linear_color_stop(top, 0.0),
                linear_color_stop(bottom, 1.0),
            ))
            .font_family(FontFamily::Display.family())
            .font_weight(FontWeight::BOLD)
            .text_size(text)
            .line_height(text)
            .text_color(white())
            .child(self.letter.clone())
    }
}

impl RenderOnce for ArrowIcon {
    fn render(
        self,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let square = div()
            .relative()
            .flex_none()
            .size(px(self.size))
            .rounded(px(self.radius));
        let drawn = self.drawn();
        match self.picture {
            Some(url) => square.child(Photo::new(url).radius(self.radius).stand_in(drawn)),
            None => square.child(drawn),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letter_is_as_large_as_the_boards_draw_it_at_every_size() {
        let measured = [12.0, 14.0, 16.0, 18.0, 20.0, 44.0, 48.0]
            .map(|size| ArrowIcon::new("D", 20.0).size(size).letter_size());
        assert_eq!(measured, [7.0, 8.0, 9.0, 10.0, 11.0, 20.0, 20.0]);
    }
}
