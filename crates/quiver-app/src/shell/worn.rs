use quiver_theme::{Mode, SidebarGlass, Tokens, WindowCoat};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Worn {
    pub mode: Mode,
    pub tokens: Tokens,
    pub coat: WindowCoat,
    pub glass: Option<SidebarGlass>,
}
