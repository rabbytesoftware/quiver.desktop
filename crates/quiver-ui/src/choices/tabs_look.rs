#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsLook {
    #[default]
    Page,
    Dialog,
}

impl TabsLook {
    pub(crate) fn padding(self) -> f32 {
        match self {
            Self::Page => 8.0,
            Self::Dialog => 12.0,
        }
    }
}
