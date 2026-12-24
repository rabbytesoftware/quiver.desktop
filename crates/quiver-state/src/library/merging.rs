mod catalog_update;
mod replaced_row;

use std::collections::BTreeSet;

use super::tree::{LibraryTree, TreeNode};
use crate::domain::ArrowEntry;
use crate::extensions::is_listed_alone;
use crate::store::CatalogStatus;

pub use catalog_update::CatalogUpdate;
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
            self.replace_arrow(row);
        }
        if update.status == CatalogStatus::Ready {
            self.merge(update.arrows);
        }
    }

    fn merge(
        &mut self,
        arrows: &[ArrowEntry],
    ) {
        let rows: Vec<&str> = arrows
            .iter()
            .filter(|arrow| is_listed_alone(arrows, arrow))
            .map(|arrow| arrow.namespace.as_str())
            .collect();
        let known: BTreeSet<&str> = rows.iter().copied().collect();
        self.keep_arrows(|arrow| known.contains(arrow));
        self.folded.retain(|arrow| known.contains(arrow.as_str()));
        for row in rows {
            self.add_at_end(row);
        }
    }

    fn replace_arrow(
        &mut self,
        row: &ReplacedRow,
    ) {
        if row.before == row.now || !self.holds(&row.before) {
            return;
        }
        self.keep_arrows(|arrow| arrow != row.now);
        self.rename_arrow(&row.before, &row.now);
        if self.folded.remove(&row.before) {
            self.folded.insert(row.now.clone());
        }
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
mod tests {
    use super::*;
    use crate::library::fixtures::{extension, plain};
    use crate::library::tree::fixtures::{folder, tree, HOST};

    fn ready(arrows: &[ArrowEntry]) -> CatalogUpdate<'_> {
        CatalogUpdate {
            host: HOST,
            status: CatalogStatus::Ready,
            arrows,
            replaced: &[],
        }
    }

    fn replaced(
        before: &str,
        now: &str,
    ) -> ReplacedRow {
        ReplacedRow {
            before: before.into(),
            now: now.into(),
        }
    }

    fn arrows(namespaces: &[&str]) -> Vec<ArrowEntry> {
        namespaces
            .iter()
            .map(|namespace| plain(namespace))
            .collect()
    }

    #[test]
    fn an_arrow_the_tree_does_not_have_goes_at_the_end_outside_folders() {
        let mut merged = tree(vec![folder("f", &["a"]), TreeNode::arrow("b")]);
        merged.follow(&ready(&arrows(&["new", "a", "b"])));
        assert_eq!(
            merged,
            tree(vec![
                folder("f", &["a"]),
                TreeNode::arrow("b"),
                TreeNode::arrow("new"),
            ])
        );
    }

    #[test]
    fn an_arrow_core_no_longer_has_leaves_and_its_folder_stays() {
        let mut merged = tree(vec![folder("f", &["a"]), TreeNode::arrow("b")]);
        merged.toggle_children("b");
        merged.follow(&ready(&[]));
        assert_eq!(merged, tree(vec![folder("f", &[])]));
    }

    #[test]
    fn merging_twice_changes_nothing() {
        let list = arrows(&["b", "a"]);
        let mut merged = tree(vec![]);
        merged.follow(&ready(&list));
        let once = merged.clone();
        merged.follow(&ready(&list));
        assert_eq!(merged, once);
    }

    #[test]
    fn an_extension_is_a_row_only_while_its_app_is_not_in_the_library() {
        let theme = extension("theme@v1", "app", None);
        let mut merged = tree(vec![]);
        merged.follow(&ready(std::slice::from_ref(&theme)));
        assert_eq!(merged, tree(vec![TreeNode::arrow("theme@v1")]));
        merged.follow(&ready(&[theme, plain("app@stable")]));
        assert_eq!(merged, tree(vec![TreeNode::arrow("app@stable")]));
    }

    #[test]
    fn extensions_that_name_each_other_stay_ordinary_rows() {
        let list = [
            extension("a", "b", Some("b")),
            extension("b", "a", Some("a")),
        ];
        let mut merged = tree(vec![]);
        merged.follow(&ready(&list));
        assert_eq!(merged, tree(["a", "b"].map(TreeNode::arrow).to_vec()));
    }

    #[test]
    fn a_saved_tree_stays_whole_until_the_catalog_is_ready() {
        let mut saved = tree(vec![folder("f", &["a"]), TreeNode::arrow("b")]);
        saved.toggle_children("b");
        for status in [CatalogStatus::Loading, CatalogStatus::Error] {
            for arrows in [&[][..], &[plain("new")][..]] {
                let mut followed = saved.clone();
                followed.follow(&CatalogUpdate {
                    status,
                    ..ready(arrows)
                });
                assert_eq!(followed, saved, "{status:?}");
            }
        }
    }

    #[test]
    fn a_tree_never_follows_the_catalog_of_another_host() {
        let saved = tree(vec![folder("f", &["a"]), TreeNode::arrow("b")]);
        let mut followed = saved.clone();
        followed.follow(&CatalogUpdate {
            host: "home-lab",
            replaced: &[replaced("a", "c")],
            ..ready(&arrows(&["c"]))
        });
        assert_eq!(followed, saved);
    }

    #[test]
    fn a_row_that_changes_version_keeps_its_place_and_its_fold() {
        let mut before = tree(vec![
            TreeNode::arrow("a"),
            folder("f", &["app@v1", "b"]),
            TreeNode::arrow("app@v2"),
        ]);
        before.toggle_children("app@v1");
        let mut expected = tree(vec![TreeNode::arrow("a"), folder("f", &["app@v2", "b"])]);
        expected.toggle_children("app@v2");
        let list = arrows(&["app@v2", "a", "b"]);
        for status in [CatalogStatus::Ready, CatalogStatus::Loading] {
            let mut changed = before.clone();
            changed.follow(&CatalogUpdate {
                status,
                replaced: &[replaced("app@v1", "app@v2")],
                ..ready(&list)
            });
            assert_eq!(changed, expected, "{status:?}");
        }
    }

    #[test]
    fn replacing_a_row_that_is_not_there_changes_nothing() {
        for row in [replaced("gone", "a"), replaced("a", "a")] {
            let mut changed = tree(vec![TreeNode::arrow("a")]);
            changed.follow(&CatalogUpdate {
                replaced: std::slice::from_ref(&row),
                ..ready(&arrows(&["a"]))
            });
            assert_eq!(changed, tree(vec![TreeNode::arrow("a")]), "{row:?}");
        }
    }
}
