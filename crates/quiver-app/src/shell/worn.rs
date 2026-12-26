use quiver_theme::{Mode, SidebarGlass, Tokens, WindowCoat};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Worn {
    pub mode: Mode,
    pub tokens: Tokens,
    pub coat: WindowCoat,
    pub sidebar_glass: Option<SidebarGlass>,
    pub rail_glass: Option<SidebarGlass>,
}
