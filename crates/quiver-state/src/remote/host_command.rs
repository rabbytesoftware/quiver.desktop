use crate::i18n::{en::remote, Key};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostCommand {
    SwitchTo,
    Rename,
    Remove,
}

impl HostCommand {
    pub fn label(self) -> Key {
        match self {
            Self::SwitchTo => remote::MENU_SWITCH,
            Self::Rename => remote::MENU_RENAME,
            Self::Remove => remote::MENU_REMOVE,
        }
    }
}
