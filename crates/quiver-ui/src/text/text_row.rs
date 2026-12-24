use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TextRow {
    pub span: Range<usize>,
    pub is_cut: bool,
}

impl TextRow {
    pub(super) fn whole(span: Range<usize>) -> Self {
        Self {
            span,
            is_cut: false,
        }
    }

    pub(super) fn cut(span: Range<usize>) -> Self {
        Self { span, is_cut: true }
    }
}
