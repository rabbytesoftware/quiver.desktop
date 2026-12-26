use super::SubmenuSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuSpec {
    pub submenus: Vec<SubmenuSpec>,
}

impl MenuSpec {}
