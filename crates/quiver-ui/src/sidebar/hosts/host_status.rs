use gpui::Hsla;

use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostStatus {
    Ready,
    Starting,
    Offline,
}

impl HostStatus {
    pub(crate) fn color(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Ready => palette.dot_ok,
            Self::Starting => palette.dot_warn,
            Self::Offline => palette.dot_off,
        }
    }
}
