use super::{ArrowMenu, ArrowNow, MenuLine};
use crate::arrow_details::live::known_by_row;
use crate::domain::ArrowDetail;
use crate::library::tree::LibraryTree;
use crate::sidebar::ArrowRow;

impl ArrowRow {
    pub fn menu(
        &self,
        now: &ArrowNow<'_>,
        tree: &LibraryTree,
    ) -> Vec<MenuLine> {
        let arrow = ArrowDetail {
            namespace: self.entry.namespace.clone(),
            name: self.entry.name.clone(),
            user_installed: true,
            ..now.detail().unwrap_or_else(|| known_by_row(&self.entry))
        };
        ArrowMenu::of(arrow, now).of_row(tree)
    }
}
