use gpui::Hsla;

use crate::motion::pointer_glide::PointerGlide;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Face {
    pub background: Hsla,
    pub text: Hsla,
    pub line: Hsla,
}

impl Face {
    pub(crate) fn under(
        self,
        there: Self,
        over: &PointerGlide,
    ) -> Self {
        Self {
            background: over.color(self.background, there.background),
            text: over.color(self.text, there.text),
            line: over.color(self.line, there.line),
        }
    }
}
