use gpui::Pixels;

#[derive(Clone, Copy)]
pub(super) struct Opened {
    pub line: u64,
    pub before: Option<u64>,
    pub head: Option<(u64, Pixels)>,
}
