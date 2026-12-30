use super::*;
use crate::domain::ArrowEntry;
use crate::library::fixtures::{extension, plain};
use crate::library::tree::fixtures::{folder, tree, HOST};

fn ready(arrows: &[ArrowEntry]) -> CatalogUpdate<'_> {
    CatalogUpdate {
        host: HOST,
        status: CatalogStatus::Ready,
        arrows,
        replaced: &[],
        switches: CatalogUpdate::NO_SWITCHES,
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
