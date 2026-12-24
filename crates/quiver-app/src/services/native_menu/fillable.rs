use muda::{IsMenuItem, Menu, Submenu};

pub(super) trait Fillable {
    fn add(
        &self,
        item: &dyn IsMenuItem,
    ) -> muda::Result<()>;
}

impl Fillable for Menu {
    fn add(
        &self,
        item: &dyn IsMenuItem,
    ) -> muda::Result<()> {
        self.append(item)
    }
}

impl Fillable for Submenu {
    fn add(
        &self,
        item: &dyn IsMenuItem,
    ) -> muda::Result<()> {
        self.append(item)
    }
}
