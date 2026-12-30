use gpui::prelude::*;
use gpui::{canvas, div, px, App, Bounds, FontWeight, Hsla, Pixels, SharedString, Window};

use crate::text::shaped_text::ShapedText;
use crate::text::tabular::tabular_features;
use crate::text::text_look::TextLook;
use crate::text::wrapped_text::{rounded, WrappedText};

const LINE_BREAK: char = '\n';

#[derive(IntoElement, Clone)]
pub struct TrackedText {
    text: SharedString,
    size: f32,
    line_height: f32,
    tracking: f32,
    color: Option<Hsla>,
    weight: FontWeight,
    family: Option<SharedString>,
    wrap: bool,
    max_lines: Option<usize>,
    breaks_after: Option<char>,
    keeps_words: bool,
    is_tabular: bool,
    indent: Pixels,
}

impl TrackedText {
    pub fn new(
        text: impl Into<SharedString>,
        size: f32,
        line_height: f32,
        tracking: f32,
        color: Hsla,
    ) -> Self {
        Self {
            text: text.into(),
            size,
            line_height,
            tracking,
            color: Some(color),
            weight: FontWeight::NORMAL,
            family: None,
            wrap: false,
            max_lines: None,
            breaks_after: None,
            keeps_words: false,
            is_tabular: false,
            indent: px(0.0),
        }
    }

    pub fn inherit_color(
        text: impl Into<SharedString>,
        size: f32,
        line_height: f32,
        tracking: f32,
    ) -> Self {
        Self {
            text: text.into(),
            size,
            line_height,
            tracking,
            color: None,
            weight: FontWeight::NORMAL,
            family: None,
            wrap: false,
            max_lines: None,
            breaks_after: None,
            keeps_words: false,
            is_tabular: false,
            indent: px(0.0),
        }
    }

    pub fn weight(
        mut self,
        weight: FontWeight,
    ) -> Self {
        self.weight = weight;
        self
    }

    pub fn family(
        mut self,
        family: impl Into<SharedString>,
    ) -> Self {
        self.family = Some(family.into());
        self
    }

    pub fn line(
        mut self,
        height: f32,
    ) -> Self {
        self.line_height = height;
        self
    }

    pub(crate) fn tabular(mut self) -> Self {
        self.is_tabular = true;
        self
    }

    pub(super) fn indented(
        mut self,
        indent: Pixels,
    ) -> Self {
        self.indent = indent;
        self
    }

    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    pub(crate) fn keeping_words(mut self) -> Self {
        self.keeps_words = true;
        self
    }

    pub(crate) fn breaking_after(
        mut self,
        mark: char,
    ) -> Self {
        self.breaks_after = Some(mark);
        self
    }

    pub fn max_lines(
        mut self,
        lines: usize,
    ) -> Self {
        self.wrap = true;
        self.max_lines = Some(lines.max(1));
        self
    }

    pub(super) fn words(&self) -> SharedString {
        match self.text.contains(LINE_BREAK) {
            true => self.text.replace(LINE_BREAK, " ").into(),
            false => self.text.clone(),
        }
    }

    pub(super) fn most_rows(
        &self,
        rows: usize,
    ) -> usize {
        self.max_lines.map_or(rows, |most| rows.min(most))
    }

    pub(super) fn look(
        &self,
        window: &Window,
    ) -> TextLook {
        let mut style = window.text_style();
        style.font_family = self.family.clone().unwrap_or(style.font_family);
        style.font_weight = self.weight;
        style.color = self.color.unwrap_or(style.color);
        if self.is_tabular {
            style.font_features = tabular_features();
        }
        TextLook {
            style,
            size: px(self.size),
            line_height: px(self.line_height),
            tracking: px(self.tracking),
            breaks_after: self.breaks_after,
            keeps_words: self.keeps_words,
        }
    }

    pub(super) fn shaped(
        &self,
        look: &TextLook,
        window: &Window,
    ) -> ShapedText {
        ShapedText::of(self.words(), look, window).indented(self.indent)
    }

    pub(crate) fn drawn_width(
        &self,
        window: &Window,
    ) -> Pixels {
        let shaped = self.shaped(&self.look(window), window);
        shaped.width().max(px(0.0)).ceil()
    }

    pub(crate) fn is_cut_at(
        &self,
        width: f32,
        window: &Window,
    ) -> bool {
        let shaped = self.shaped(&self.look(window), window);
        let rows = shaped.rows(Some(px(width))).len();
        self.most_rows(rows) < rows
    }

    pub(crate) fn rows_at(
        &self,
        width: f32,
        window: &Window,
    ) -> usize {
        let shaped = self.shaped(&self.look(window), window);
        let rows = shaped.rows(Some(rounded(px(width)))).len();
        self.most_rows(rows).max(1)
    }

    fn paint(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let look = self.look(window);
        let shaped = self.shaped(&look, window);
        let ellipsis = ShapedText::ellipsis(&look, window).width();
        let row = shaped.on_one_row(bounds.size.width, ellipsis);
        shaped.paint_row(row, bounds.origin, &look, window);
    }
}

impl RenderOnce for TrackedText {
    fn render(
        self,
        window: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        if self.wrap {
            return WrappedText(self).into_any_element();
        }
        let height = px(self.line_height);
        let width = self.drawn_width(window);
        let line = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| self.paint(bounds, window),
        );
        div()
            .relative()
            .flex_shrink()
            .min_w_0()
            .w(width)
            .max_w_full()
            .h(height)
            .child(line.size_full())
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_break_is_shown_as_a_space() {
        for (text, shown) in [("one\ntwo\n", "one two "), ("one two", "one two")] {
            let text = TrackedText::inherit_color(text, 14.0, 18.0, 0.0);
            assert_eq!(text.words(), shown);
        }
    }
}
