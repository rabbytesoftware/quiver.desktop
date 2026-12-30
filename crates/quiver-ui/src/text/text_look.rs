use gpui::{Pixels, TextStyle};

pub(super) struct TextLook {
    pub style: TextStyle,
    pub size: Pixels,
    pub line_height: Pixels,
    pub tracking: Pixels,
    pub breaks_after: Option<char>,
    pub keeps_words: bool,
}
