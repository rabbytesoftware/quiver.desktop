use std::ops::Range;

use gpui::{
    px, Pixels, SharedString, StrikethroughStyle, TextRun, TextStyle, UnderlineStyle, Window,
};

use crate::text::flowing::flowing_look::FlowingLook;
use crate::text::flowing::flowing_piece::FlowingPiece;
use crate::text::flowing::fragment::Fragment;

const BESIDE_CODE: Pixels = px(4.0);
const DECORATION: Pixels = px(1.0);

pub(super) struct Shaping<'a> {
    pub pieces: &'a [FlowingPiece],
    pub look: &'a FlowingLook,
    pub style: TextStyle,
    pub window: &'a Window,
}

impl Shaping<'_> {
    pub fn text(&self) -> String {
        self.pieces
            .iter()
            .map(|piece| piece.text.as_ref())
            .collect()
    }

    pub fn width_of(
        &self,
        span: &Range<usize>,
    ) -> Pixels {
        let fragments = self.fragments(span);
        fragments.last().map_or(px(0.0), Fragment::right)
    }

    pub fn fragments(
        &self,
        span: &Range<usize>,
    ) -> Vec<Fragment> {
        let (mut start, mut left) = (0, px(0.0));
        let mut fragments = Vec::new();
        for piece in self.pieces {
            let whole = start..start + piece.text.len();
            start = whole.end;
            let part = whole.start.max(span.start)..whole.end.min(span.end);
            if part.is_empty() {
                continue;
            }
            let fragment = self.fragment(piece, whole, part, left);
            left = fragment.right();
            fragments.push(fragment);
        }
        fragments
    }

    fn fragment(
        &self,
        piece: &FlowingPiece,
        whole: Range<usize>,
        part: Range<usize>,
        left: Pixels,
    ) -> Fragment {
        let text = &piece.text[part.start - whole.start..part.end - whole.start];
        let size = match piece.is_code {
            true => self.look.code_size,
            false => self.look.size,
        };
        let text = SharedString::from(text.to_owned());
        let run = self.run(piece, text.len());
        let system = self.window.text_system();
        let beside = match piece.is_code {
            true => BESIDE_CODE,
            false => px(0.0),
        };
        let starts_it = part.start == whole.start;
        let ends_it = part.end == whole.end;
        Fragment {
            line: system.shape_line(text, size, &[run], None),
            before: starts_it.then_some(beside).unwrap_or_default(),
            after: ends_it.then_some(beside).unwrap_or_default(),
            span: part,
            left,
            is_code: piece.is_code,
            link: piece.link.clone(),
        }
    }

    fn run(
        &self,
        piece: &FlowingPiece,
        length: usize,
    ) -> TextRun {
        let mut run = self.style.to_run(length);
        run.color = self.look.ink;
        run.font.weight = piece.weight;
        run.font.style = piece.style;
        if piece.is_code {
            run.font.family = self.look.code_family.clone();
        }
        run.underline = piece.link.as_ref().map(|_| UnderlineStyle {
            thickness: DECORATION,
            ..UnderlineStyle::default()
        });
        run.strikethrough = piece.is_struck.then(|| StrikethroughStyle {
            thickness: DECORATION,
            ..StrikethroughStyle::default()
        });
        run
    }
}
