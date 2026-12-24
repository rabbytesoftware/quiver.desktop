use gpui::Hsla;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Face {
    pub background: Hsla,
    pub text: Hsla,
    pub line: Hsla,
}
