use super::MenuItemSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmenuSpec {
    pub title: &'static str,
    pub items: Vec<MenuItemSpec>,
}
