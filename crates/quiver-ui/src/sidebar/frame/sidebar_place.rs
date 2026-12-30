#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarPlace {
    #[default]
    Docked,
    Hidden,
    Peeking,
}

impl SidebarPlace {
    pub(crate) fn is_shown(self) -> bool {
        self != Self::Hidden
    }
}
