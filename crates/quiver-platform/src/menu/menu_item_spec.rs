use super::MenuAction;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItemSpec {
    Action {
        action: MenuAction,
        label: &'static str,
        shortcut: Option<&'static str>,
    },
    Separator,
}
