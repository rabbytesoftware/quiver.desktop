mod catalog_update;
mod replaced_row;

use std::collections::BTreeSet;

use super::rows::version_used_last;
use super::tree::{LibraryTree, TreeNode};
use super::LibraryArrow;
use crate::store::CatalogStatus;

pub use catalog_update::CatalogUpdate;
pub use replaced_row::ReplacedRow;

pub fn parent_row<'a>(
    arrow: &LibraryArrow,
    arrows: &'a [LibraryArrow],
) -> Option<&'a LibraryArrow> {
    let extends = arrow.extends.as_ref()?;
    let installed_in = arrow.parent.as_deref();
    let apps = || arrows.iter().filter(|app| !app.is_extension());
    apps()
        .find(|app| Some(app.entry.namespace.as_str()) == installed_in)
        .or_else(|| version_used_last(&extends.namespace, apps()))
}

pub fn extensions_under<'a>(
    app: &LibraryArrow,
    arrows: &'a [LibraryArrow],
) -> Vec<&'a LibraryArrow> {
    arrows
        .iter()
        .filter(|arrow| {
            parent_row(arrow, arrows)
                .is_some_and(|parent| parent.entry.namespace == app.entry.namespace)
        })
        .collect()
}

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
        arrows: &[LibraryArrow],
    ) {
        let rows: Vec<&str> = arrows
            .iter()
            .filter(|arrow| parent_row(arrow, arrows).is_none())
            .map(|arrow| arrow.entry.namespace.as_str())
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
    use crate::library::library_arrow::fixtures::{extension, plain, used};
    use crate::library::tree::fixtures::{folder, tree, HOST};

    fn ready(arrows: &[LibraryArrow]) -> CatalogUpdate<'_> {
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

    fn arrows(namespaces: &[&str]) -> Vec<LibraryArrow> {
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
    fn an_extension_belongs_to_the_row_it_is_in_or_to_the_version_used_last() {
        let list = [
            plain("app@never"),
            used("app@old", "2026-01-01T00:00:00Z"),
            used("app@recent", "2026-02-01T00:00:00Z"),
            plain("other@v1"),
        ];
        let cases = [
            (extension("x", "app", Some("app@old")), Some("app@old")),
            (extension("x", "app", None), Some("app@recent")),
            (extension("x", "app", Some("app@gone")), Some("app@recent")),
            (extension("x", "other", None), Some("other@v1")),
            (extension("x", "missing", None), None),
            (plain("x"), None),
        ];
        for (arrow, expected) in cases {
            let found = parent_row(&arrow, &list).map(|app| app.entry.namespace.as_str());
            assert_eq!(found, expected, "{arrow:?}");
        }
    }

    #[test]
    fn the_first_version_wins_when_none_was_used() {
        let list = [plain("app@a"), plain("app@b")];
        let found = parent_row(&extension("x", "app", None), &list);
        assert_eq!(found, Some(&list[0]));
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
    fn each_version_shows_its_own_extensions() {
        let list = [
            used("app@old", "2026-01-01T00:00:00Z"),
            used("app@recent", "2026-02-01T00:00:00Z"),
            extension("in-old", "app", Some("app@old")),
            extension("not-installed", "app", None),
        ];
        for (app, expected) in [(&list[0], &list[2]), (&list[1], &list[3])] {
            assert_eq!(extensions_under(app, &list), [expected]);
        }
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
