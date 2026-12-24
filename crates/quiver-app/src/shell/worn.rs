use quiver_theme::{Mode, Tokens, WindowCoat};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Worn {
    pub mode: Mode,
    pub tokens: Tokens,
    pub coat: WindowCoat,
}
