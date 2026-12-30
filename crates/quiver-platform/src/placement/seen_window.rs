use super::Frame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SeenWindow {
    Free(Frame),
    Maximized(Frame),
    FullScreen,
}
