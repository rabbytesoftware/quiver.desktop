use gpui::{Hsla, Pixels, SharedString};

#[derive(Debug, Clone, PartialEq)]
pub struct FlowingLook {
    pub size: Pixels,
    pub line_height: Pixels,
    pub ink: Hsla,
    pub code_family: SharedString,
    pub code_size: Pixels,
    pub code_ground: Hsla,
}
