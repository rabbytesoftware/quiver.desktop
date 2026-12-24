mod catalog_update;
mod library_read;
mod replaced_row;
mod switched;

use std::collections::BTreeSet;

use super::tree::{LibraryTree, TreeNode};
use crate::extensions::is_listed_alone;
use crate::namespace::bare_namespace;
use crate::store::CatalogStatus;

pub use catalog_update::CatalogUpdate;
pub use library_read::LibraryRead;
pub use replaced_row::ReplacedRow;

impl LibraryTree {
    pub fn follow(
        &mut self,
        update: &CatalogUpdate<'_>,
    ) {
        if update.host != self.host {
            return;
        }
        for row in update.replaced {
            self.replace_arrow(&row.before, &row.now);
        }
        if update.status == CatalogStatus::Ready {
            self.merge(update);
        }
    }

    fn merge(
        &mut self,
        update: &CatalogUpdate<'_>,
    ) {
        let arrows = update.arrows;
        let rows: Vec<&str> = arrows
            .iter()
            .filter(|arrow| is_listed_alone(arrows, arrow))
            .map(|arrow| arrow.namespace.as_str())
            .collect();
        let library = rows.iter().map(ToString::to_string).collect();
        let undecided = self.follow_switches(&library, arrows, update.read);
        let waits = |arrow: &str| undecided.contains(bare_namespace(arrow));
        self.keep_arrows(|arrow| library.contains(arrow) || waits(arrow));
        self.forget_folds();
        for row in rows.into_iter().filter(|row| !waits(row)) {
            self.add_at_end(row);
        }
    }

    fn forget_folds(&mut self) {
        let placed: BTreeSet<String> = self.placed().map(Into::into).collect();
        self.folded.retain(|arrow| placed.contains(arrow));
    }

    fn add_at_end(
        &mut self,
        namespace: &str,
    ) {
        if !self.holds(namespace) {
            self.nodes.push(TreeNode::arrow(namespace));
        }
    }
}

#[cfg(test)]
mod tests;
