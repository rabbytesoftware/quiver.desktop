use gpui::{FontStyle, FontWeight, SharedString};

#[derive(Debug, Clone, PartialEq)]
pub struct FlowingPiece {
    pub text: SharedString,
    pub weight: FontWeight,
    pub style: FontStyle,
    pub is_struck: bool,
    pub is_code: bool,
    pub link: Option<SharedString>,
}
