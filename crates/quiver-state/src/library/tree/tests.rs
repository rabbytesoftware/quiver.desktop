use super::fixtures::{folder, tree, HOST};
use super::*;
use crate::persistence::InMemoryKeyValueStore;

fn sample() -> LibraryTree {
    tree(vec![
        TreeNode::arrow("a"),
        folder("f", &["b", "c"]),
        TreeNode::arrow("d"),
    ])
}

#[test]
fn each_host_reads_its_own_tree_back() {
    let store = InMemoryKeyValueStore::new();
    let mut saved = sample();
    saved.toggle_children("a");
    saved.save(&store).unwrap();
    assert_eq!(LibraryTree::load(&store, HOST), Ok(saved));
    assert_eq!(
        LibraryTree::load(&store, "home-lab"),
        Ok(LibraryTree::empty("home-lab"))
    );
}

#[test]
fn a_tree_that_cannot_be_read_says_so() {
    let store = InMemoryKeyValueStore::new();
    store.set(HOST, "{not a tree").unwrap();
    assert!(LibraryTree::load(&store, HOST).is_err());
}

#[test]
fn a_new_folder_goes_on_top_and_is_open() {
    let mut changed = tree(vec![TreeNode::arrow("a")]);
    changed.add_folder("folder-1", "New folder");
    assert_eq!(
        changed,
        tree(vec![
            TreeNode::Folder(Folder {
                id: "folder-1".into(),
                name: "New folder".into(),
                open: true,
                arrows: vec![],
            }),
            TreeNode::arrow("a"),
        ])
    );
}

#[test]
fn a_folder_id_is_never_given_twice() {
    for (taken, expected) in [
        (vec![], "folder-1"),
        (vec!["folder-1"], "folder-2"),
        (vec!["folder-2"], "folder-3"),
        (vec!["folder-1", "folder-3"], "folder-4"),
    ] {
        let nodes = taken.iter().map(|id| folder(id, &[])).collect();
        assert_eq!(tree(nodes).next_folder_id(), expected, "{taken:?}");
    }
}

#[test]
fn a_folder_takes_the_typed_name_and_keeps_the_old_one_when_it_is_blank() {
    for (typed, expected) in [(" Work ", "Work"), ("", "F"), ("   ", "F")] {
        let mut changed = tree(vec![folder("f", &[])]);
        changed.rename_folder("f", typed);
        let names: Vec<&str> = changed.folders().map(|f| f.name.as_str()).collect();
        assert_eq!(names, [expected], "{typed:?}");
    }
}

#[test]
fn removing_a_folder_leaves_its_arrows_where_it_was() {
    let mut changed = sample();
    changed.remove_folder("f");
    assert_eq!(
        changed,
        tree(["a", "b", "c", "d"].map(TreeNode::arrow).to_vec())
    );
}

#[test]
fn removing_a_folder_that_is_not_there_changes_nothing() {
    for id in ["a", "gone"] {
        let mut changed = sample();
        changed.remove_folder(id);
        assert_eq!(changed, sample(), "{id}");
    }
}

#[test]
fn a_folder_opens_and_closes() {
    let mut changed = sample();
    changed.toggle_folder("f");
    assert_eq!(
        changed.folders().map(|f| f.open).collect::<Vec<_>>(),
        [false]
    );
    changed.toggle_folder("f");
    assert_eq!(changed, sample());
}

#[test]
fn a_row_folds_its_children_and_unfolds_them() {
    let mut changed = sample();
    changed.toggle_children("a");
    assert_eq!(changed.folded, BTreeSet::from(["a".to_owned()]));
    changed.toggle_children("a");
    assert_eq!(changed, sample());
}

#[test]
fn a_removed_arrow_leaves_the_tree_wherever_it_was() {
    let mut changed = sample();
    changed.toggle_children("b");
    changed.remove_arrow("a");
    changed.remove_arrow("b");
    assert_eq!(
        changed,
        tree(vec![folder("f", &["c"]), TreeNode::arrow("d")])
    );
}

#[test]
fn an_arrow_names_the_folder_it_is_in() {
    for (namespace, expected) in [("a", None), ("b", Some("f")), ("gone", None)] {
        let tree = sample();
        let found = tree.folder_of(namespace).map(|folder| folder.id.as_str());
        assert_eq!(found, expected, "{namespace}");
    }
}
