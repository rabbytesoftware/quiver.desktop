use std::ops::Range;
use std::sync::Arc;

use gpui::{
    point, px, FontFeatures, FontId, Pixels, Point, ShapedGlyph, SharedString, TextRun, Window,
};

use crate::text::baseline::{baseline_of, down_to_the_nearest_pixel};
use crate::text::digit_runs::runs_of;
use crate::text::text_look::TextLook;
use crate::text::text_row::TextRow;

const ELLIPSIS: &str = "…";
const LIGATURES: [&str; 2] = ["liga", "clig"];
const OFF: u32 = 0;
const JOINTS: [char; 4] = ['-', '_', '/', '.'];
const NEAR_THE_END: f32 = 2.0 / 3.0;

pub(super) struct ShapedText {
    glyphs: Vec<(FontId, ShapedGlyph)>,
    advance: Vec<Pixels>,
    spaces: Vec<bool>,
    word_ends: Vec<bool>,
    joints: Vec<bool>,
    keeps_words: bool,
    baseline: Pixels,
    indent: Pixels,
}

fn apart(mut run: TextRun) -> TextRun {
    let features = LIGATURES.map(|feature| (feature.to_owned(), OFF));
    run.font.features = FontFeatures(Arc::new(features.into()));
    run
}

impl ShapedText {
    pub(super) fn of(
        text: SharedString,
        look: &TextLook,
        window: &Window,
    ) -> Self {
        let runs = match look.tracking == px(0.0) {
            true => runs_of(&text, &look.style),
            false => vec![apart(look.style.to_run(text.len()))],
        };
        let line = window
            .text_system()
            .shape_line(text.clone(), look.size, &runs, None);
        let glyphs: Vec<_> = line
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(|glyph| (run.font_id, glyph.clone())))
            .collect();
        let places = glyphs.iter().map(|(_, glyph)| glyph.position.x);
        let advance = places
            .chain([line.width])
            .enumerate()
            .map(|(index, place)| place + look.tracking * index as f32)
            .collect();
        let shows = |glyph: &ShapedGlyph, mark: char| {
            let rest = text.get(glyph.index..);
            rest.is_some_and(|rest| rest.starts_with(mark))
        };
        let ends_a_word =
            |glyph: &ShapedGlyph| look.breaks_after.is_some_and(|mark| shows(glyph, mark));
        let spaces = glyphs.iter().map(|(_, glyph)| shows(glyph, ' ')).collect();
        let is_joint = |glyph: &ShapedGlyph| JOINTS.iter().any(|mark| shows(glyph, *mark));
        let joints = glyphs.iter().map(|(_, glyph)| is_joint(glyph)).collect();
        let word_ends = glyphs.iter().map(|(_, glyph)| ends_a_word(glyph)).collect();
        Self {
            glyphs,
            advance,
            spaces,
            word_ends,
            joints,
            keeps_words: look.keeps_words,
            baseline: baseline_of(&line, look.line_height),
            indent: px(0.0),
        }
    }

    pub(super) fn indented(
        mut self,
        indent: Pixels,
    ) -> Self {
        self.indent = indent;
        self
    }

    pub(super) fn ellipsis(
        look: &TextLook,
        window: &Window,
    ) -> Self {
        Self::of(ELLIPSIS.into(), look, window)
    }

    pub(super) fn width(&self) -> Pixels {
        self.width_of(&self.whole())
    }

    pub(super) fn width_of(
        &self,
        span: &Range<usize>,
    ) -> Pixels {
        self.indent_of(span) + self.advance[span.end] - self.advance[span.start]
    }

    fn indent_of(
        &self,
        span: &Range<usize>,
    ) -> Pixels {
        match span.start {
            0 => self.indent,
            _ => px(0.0),
        }
    }

    pub(super) fn on_one_row(
        &self,
        width: Pixels,
        ellipsis: Pixels,
    ) -> TextRow {
        if self.width() <= width {
            return TextRow::whole(self.whole());
        }
        TextRow::cut(0..self.last_that_fits(0, width - ellipsis))
    }

    pub(super) fn rows(
        &self,
        width: Option<Pixels>,
    ) -> Vec<Range<usize>> {
        let mut rows = Vec::new();
        for word in self.words() {
            for piece in self.pieces(word, width) {
                self.flow(piece, width, &mut rows);
            }
        }
        rows
    }

    pub(super) fn longest_word(&self) -> Pixels {
        let widths = self.words().into_iter().map(|word| self.width_of(&word));
        widths.fold(px(0.0), Pixels::max)
    }

    pub(super) fn cut_from(
        &self,
        from: usize,
        room: Pixels,
    ) -> TextRow {
        let end = self.last_that_fits(from, room);
        let written = (from..end).rev().find(|index| !self.spaces[*index]);
        TextRow::cut(from..written.map_or(from, |index| index + 1))
    }

    pub(super) fn paint(
        &self,
        span: Range<usize>,
        corner: Point<Pixels>,
        look: &TextLook,
        window: &mut Window,
    ) {
        let start = corner.x + self.indent_of(&span) - self.advance[span.start];
        let baseline = corner.y + self.baseline;
        let baseline = baseline + down_to_the_nearest_pixel(baseline, window);
        for index in span {
            let (font, glyph) = &self.glyphs[index];
            let place = point(start + self.advance[index], baseline);
            let painted = match glyph.is_emoji {
                true => window.paint_emoji(place, *font, glyph.id, look.size),
                false => window.paint_glyph(place, *font, glyph.id, look.size, look.style.color),
            };
            if let Err(error) = painted {
                log::warn!("a letter could not be drawn: {error}");
            }
        }
    }

    pub(super) fn paint_row(
        &self,
        row: TextRow,
        corner: Point<Pixels>,
        look: &TextLook,
        window: &mut Window,
    ) {
        let end = corner + point(self.width_of(&row.span), px(0.0));
        self.paint(row.span, corner, look, window);
        if row.is_cut {
            let ellipsis = Self::ellipsis(look, window);
            ellipsis.paint(ellipsis.whole(), end, look, window);
        }
    }

    fn whole(&self) -> Range<usize> {
        0..self.glyphs.len()
    }

    fn last_that_fits(
        &self,
        from: usize,
        room: Pixels,
    ) -> usize {
        (from..=self.glyphs.len())
            .rev()
            .find(|end| self.width_of(&(from..*end)) <= room)
            .unwrap_or(from)
    }

    fn words(&self) -> Vec<Range<usize>> {
        let count = self.spaces.len();
        let mut words = Vec::new();
        let mut read = 0;
        while let Some(start) = (read..count).find(|index| !self.spaces[*index]) {
            read = self.end_of_word(start);
            words.push(start..read);
        }
        words
    }

    fn end_of_word(
        &self,
        start: usize,
    ) -> usize {
        let count = self.spaces.len();
        let last = (start..count).find(|index| self.spaces[*index] || self.word_ends[*index]);
        last.map_or(count, |index| index + usize::from(self.word_ends[index]))
    }

    fn pieces(
        &self,
        word: Range<usize>,
        width: Option<Pixels>,
    ) -> Vec<Range<usize>> {
        let is_too_wide = |width: &Pixels| !self.keeps_words && self.width_of(&word) > *width;
        let Some(width) = width.filter(is_too_wide) else {
            return vec![word];
        };
        let anywhere = Self::cut_at(&word, |from| self.end_of_row(from, word.end, width));
        let after_joints = Self::cut_at(&word, |from| self.end_at_a_joint(from, word.end, width));
        match after_joints.len() > anywhere.len() {
            true => anywhere,
            false => after_joints,
        }
    }

    fn cut_at(
        word: &Range<usize>,
        end_after: impl Fn(usize) -> usize,
    ) -> Vec<Range<usize>> {
        let mut pieces = Vec::new();
        let mut from = word.start;
        while from < word.end {
            let end = end_after(from);
            pieces.push(from..end);
            from = end;
        }
        pieces
    }

    fn end_of_row(
        &self,
        from: usize,
        last: usize,
        width: Pixels,
    ) -> usize {
        self.last_that_fits(from, width).clamp(from + 1, last)
    }

    fn end_at_a_joint(
        &self,
        from: usize,
        last: usize,
        width: Pixels,
    ) -> usize {
        let end = self.end_of_row(from, last, width);
        if end == last {
            return end;
        }
        let is_near = |end: &usize| self.width_of(&(from..*end)) >= width * NEAR_THE_END;
        let mut ends = (from + 1..=end).rev().take_while(is_near);
        ends.find(|end| self.joints[*end - 1]).unwrap_or(end)
    }

    fn flow(
        &self,
        word: Range<usize>,
        width: Option<Pixels>,
        rows: &mut Vec<Range<usize>>,
    ) {
        let fits = |row: &Range<usize>| {
            let grown = self.width_of(&(row.start..word.end));
            width.is_none_or(|width| grown <= width)
        };
        match rows.last_mut().filter(|row| fits(row)) {
            Some(row) => row.end = word.end,
            None => rows.push(word),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    fn rows(
        text: &str,
        letters: usize,
        cx: &mut TestAppContext,
    ) -> Vec<String> {
        let window = cx.add_empty_window();
        window.update(|window, _| {
            let look = TextLook {
                style: window.text_style(),
                size: px(13.0),
                line_height: px(18.0),
                tracking: px(0.0),
                breaks_after: None,
                keeps_words: false,
            };
            let shaped = ShapedText::of(text.to_owned().into(), &look, window);
            let room = shaped.width_of(&(0..letters)) + px(0.1);
            let rows = shaped.rows(Some(room)).into_iter();
            rows.map(|row| text[row].to_owned()).collect()
        })
    }

    #[gpui::test]
    fn a_word_that_is_too_wide_breaks_after_a_mark_near_the_end_when_that_costs_no_row(
        cx: &mut TestAppContext
    ) {
        for (text, letters, expected) in [
            ("aaaa-aaaa_aaa", 10, vec!["aaaa-aaaa_", "aaa"]),
            ("aaaa/aaaa_aaaa", 7, vec!["aaaa/aa", "aa_aaaa"]),
            ("aaaaaa.aaaaaa", 9, vec!["aaaaaa.", "aaaaaa"]),
            ("a-aaaaaaaaaaa", 9, vec!["a-aaaaaaa", "aaaa"]),
            ("aaaaaaaaaaaaa", 9, vec!["aaaaaaaaa", "aaaa"]),
            ("aa a-a", 6, vec!["aa a-a"]),
        ] {
            assert_eq!(rows(text, letters, cx), expected, "{text}");
        }
    }
}
