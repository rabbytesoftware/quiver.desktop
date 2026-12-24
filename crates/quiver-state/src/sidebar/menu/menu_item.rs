use super::{MenuCommand, MenuLabel};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub label: MenuLabel,
    pub command: MenuCommand,
    pub is_checked: bool,
}
