use std::ops::Range;

use gpui::{point, px, size, Bounds, Pixels, Point, SharedString};

use crate::text::flowing::fragment::Fragment;
use crate::text::flowing::shaping::Shaping;

pub(super) struct LaidText {
    pub rows: Vec<Vec<Fragment>>,
    pub baseline: Pixels,
    line_height: Pixels,
}

impl LaidText {
    pub fn of(
        shaping: &Shaping<'_>,
        room: Option<Pixels>,
    ) -> Self {
        let text = shaping.text();
        let spans = rows_of(&text, shaping, room);
        let rows = spans.iter().map(|span| shaping.fragments(span)).collect();
        let look = shaping.look;
        let body = shaping.style.to_run(1);
        let system = shaping.window.text_system();
        let body = system.shape_line(" ".into(), look.size, &[body], None);
        let above = (look.line_height - body.ascent - body.descent) / 2.0;
        Self {
            rows,
            baseline: above + body.ascent,
            line_height: look.line_height,
        }
    }

    pub fn widest(&self) -> Pixels {
        let rows = self.rows.iter().filter_map(|row| row.last());
        rows.map(Fragment::right).fold(px(0.0), Pixels::max)
    }

    pub fn height(&self) -> Pixels {
        self.line_height * self.rows.len() as f32
    }

    pub fn top_of(
        &self,
        row: usize,
    ) -> Pixels {
        self.line_height * row as f32
    }

    pub fn index_at(
        &self,
        place: Point<Pixels>,
    ) -> usize {
        let row = (place.y / self.line_height).floor().max(0.0) as usize;
        let Some(row) = self.rows.get(row.min(self.rows.len().saturating_sub(1))) else {
            return 0;
        };
        let under = row.iter().find(|fragment| place.x < fragment.right());
        let nearest = under.or(row.last());
        nearest.map_or(0, |fragment| fragment.index_at(place.x))
    }

    pub fn link_at(
        &self,
        place: Point<Pixels>,
    ) -> Option<SharedString> {
        if place.y < px(0.0) {
            return None;
        }
        let row = self.rows.get((place.y / self.line_height) as usize)?;
        let is_there = |fragment: &&Fragment| (fragment.left..fragment.right()).contains(&place.x);
        row.iter().find(is_there)?.link.clone()
    }

    pub fn places_of_links(&self) -> Vec<Bounds<Pixels>> {
        let rows = self.rows.iter().enumerate();
        let fragments =
            rows.flat_map(|(row, fragments)| fragments.iter().map(move |part| (row, part)));
        fragments
            .filter(|(_, fragment)| fragment.link.is_some())
            .map(|(row, fragment)| Bounds {
                origin: point(fragment.left, self.top_of(row)),
                size: size(fragment.width(), self.line_height),
            })
            .collect()
    }

    pub fn marked_in(
        &self,
        row: usize,
        span: &Range<usize>,
    ) -> Option<(Pixels, Option<Pixels>)> {
        let row = self.rows.get(row)?;
        let (first, last) = (row.first()?, row.last()?);
        if span.is_empty() || span.end <= first.span.start || span.start > last.span.end {
            return None;
        }
        let x_of = |index: usize| {
            let holds = row.iter().find(|fragment| index < fragment.span.end);
            holds.unwrap_or(last).x_of(index)
        };
        let ends_here = span.end <= last.span.end;
        Some((x_of(span.start), ends_here.then(|| x_of(span.end))))
    }
}

fn is_blank(
    text: &str,
    span: &Range<usize>,
) -> bool {
    text[span.clone()].trim_matches(' ').is_empty()
}

fn words_of(text: &str) -> Vec<Range<usize>> {
    let mut words: Vec<Range<usize>> = Vec::new();
    for word in text.split_inclusive(' ') {
        let start = words.last().map_or(0, |word| word.end);
        let end = start + word.len();
        match words
            .last_mut()
            .filter(|last| word == " " || is_blank(text, last))
        {
            Some(last) => last.end = end,
            None => words.push(start..end),
        }
    }
    words
}

fn written(
    text: &str,
    span: &Range<usize>,
) -> Range<usize> {
    span.start..span.start + text[span.clone()].trim_end_matches(' ').len()
}

fn rows_of(
    text: &str,
    shaping: &Shaping<'_>,
    room: Option<Pixels>,
) -> Vec<Range<usize>> {
    let Some(room) = room else {
        return std::iter::once(0..text.len()).collect();
    };
    let mut rows: Vec<Range<usize>> = std::iter::once(0..0).collect();
    let mut reached = px(0.0);
    for word in words_of(text) {
        let needed = shaping.width_of(&written(text, &word));
        let row = rows.last().map_or(0, |row| row.start);
        if row < word.start && reached + needed > room {
            rows.push(word.start..word.start);
            reached = px(0.0);
        }
        if needed > room {
            cut_into(&mut rows, text, &written(text, &word), shaping, room);
        }
        let Some(row) = rows.last_mut() else {
            continue;
        };
        reached += shaping.width_of(&word);
        if row.start > word.start {
            reached = shaping.width_of(&(row.start..word.end));
        }
        row.end = word.end;
    }
    rows.iter().map(|row| written(text, row)).collect()
}

fn cut_into(
    rows: &mut Vec<Range<usize>>,
    text: &str,
    word: &Range<usize>,
    shaping: &Shaping<'_>,
    room: Pixels,
) {
    let mut from = word.start;
    let letters = text[word.clone()].char_indices();
    let ends = letters.map(|(at, letter)| word.start + at + letter.len_utf8());
    let mut fitting = from;
    for end in ends {
        let fits = shaping.width_of(&(from..end)) <= room;
        if !fits && !is_blank(text, &(from..fitting)) {
            rows.push(fitting..fitting);
            from = fitting;
        }
        fitting = end;
        if let Some(row) = rows.last_mut() {
            row.end = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{black, FontStyle, FontWeight, TestAppContext};

    use super::*;
    use crate::text::flowing::flowing_look::FlowingLook;
    use crate::text::flowing::flowing_piece::FlowingPiece;

    fn look() -> FlowingLook {
        FlowingLook {
            size: px(14.0),
            line_height: px(22.0),
            ink: black(),
            code_family: "JetBrains Mono".into(),
            code_size: px(12.0),
            code_ground: black(),
        }
    }

    fn piece(
        text: &str,
        link: Option<&str>,
    ) -> FlowingPiece {
        FlowingPiece {
            text: text.to_owned().into(),
            weight: FontWeight::NORMAL,
            style: FontStyle::Normal,
            is_code: false,
            link: link.map(|link| link.to_owned().into()),
        }
    }

    #[gpui::test]
    fn a_link_has_a_place_on_every_row_it_is_written_on(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();
        let look = look();
        let pieces = [
            piece("See ", None),
            piece("the long guide", Some("a")),
            piece(" first", None),
        ];
        for (room, rows) in [(600.0, 1), (60.0, 3)] {
            let text = window.update(|window, _| {
                let shaping = Shaping {
                    pieces: &pieces,
                    look: &look,
                    style: window.text_style(),
                    window,
                };
                LaidText::of(&shaping, Some(px(room)))
            });
            let places = text.places_of_links();
            assert_eq!(places.len(), rows, "{room}");
            for place in places {
                assert_eq!(text.link_at(place.center()), Some("a".into()));
                let beside = point(place.right() + px(1.0), place.center().y);
                assert_eq!(text.link_at(beside), None);
            }
        }
    }

    #[gpui::test]
    fn no_letter_is_lost_and_no_row_is_empty_at_any_width(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();
        let look = look();
        let ends = [
            "see  aaaaaaaaaaaaaaaaaaaa   the end  ",
            "  aaaaaaaaaaaaaaaaaaaa",
        ];
        for (text, room) in ends
            .iter()
            .flat_map(|text| (8..240).map(move |room| (*text, room)))
        {
            let pieces = [piece(text, None)];
            let rows = window.update(|window, _| {
                let shaping = Shaping {
                    pieces: &pieces,
                    look: &look,
                    style: window.text_style(),
                    window,
                };
                rows_of(text, &shaping, Some(px(room as f32)))
            });
            let written: String = rows.iter().map(|row| &text[row.clone()]).collect();
            assert_eq!(written.replace(' ', ""), text.replace(' ', ""), "{room}");
            assert!(
                rows.iter().all(|row| !is_blank(text, row)),
                "{room}: {rows:?}"
            );
            let later = rows.iter().skip(1).map(|row| &text[row.clone()]);
            assert!(
                later.into_iter().all(|row| !row.starts_with(' ')),
                "{room}: {rows:?}"
            );
        }
    }
}
