mod folder;
mod tree_node;

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::persistence::KeyValueStore;

pub use folder::Folder;
pub use tree_node::TreeNode;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryTree {
    #[serde(skip)]
    pub(super) host: String,
    pub nodes: Vec<TreeNode>,
    #[serde(default)]
    pub folded: BTreeSet<String>,
}

impl LibraryTree {
    pub fn empty(host: &str) -> Self {
        Self {
            host: host.to_owned(),
            nodes: Vec::new(),
            folded: BTreeSet::new(),
        }
    }

    pub fn load(
        store: &dyn KeyValueStore,
        host: &str,
    ) -> Self {
        let Ok(Some(saved)) = store.get(host) else {
            return Self::empty(host);
        };
        let read = serde_json::from_str(&saved).unwrap_or_else(|error| {
            log::warn!("the saved library of {host} cannot be read: {error}");
            Self::empty(host)
        });
        Self {
            host: host.to_owned(),
            ..read
        }
    }

    pub fn save(
        &self,
        store: &dyn KeyValueStore,
    ) -> Result<(), String> {
        let text = serde_json::to_string(self).map_err(|error| error.to_string())?;
        store.set(&self.host, &text)
    }

    pub fn folders(&self) -> impl Iterator<Item = &Folder> {
        self.nodes.iter().filter_map(TreeNode::as_folder)
    }

    pub fn folder_of(
        &self,
        namespace: &str,
    ) -> Option<&Folder> {
        self.folders()
            .find(|folder| folder.arrows.iter().any(|arrow| arrow == namespace))
    }

    pub fn holds(
        &self,
        namespace: &str,
    ) -> bool {
        self.placed().any(|arrow| arrow == namespace)
    }

    pub fn next_folder_id(&self) -> String {
        let taken: BTreeSet<&str> = self.folders().map(|folder| folder.id.as_str()).collect();
        let mut number = taken.len() + 1;
        while taken.contains(folder_id(number).as_str()) {
            number += 1;
        }
        folder_id(number)
    }

    pub fn add_folder(
        &mut self,
        id: &str,
        name: &str,
    ) {
        self.nodes.insert(
            0,
            TreeNode::Folder(Folder {
                id: id.to_owned(),
                name: name.to_owned(),
                open: true,
                arrows: Vec::new(),
            }),
        );
    }

    pub fn rename_folder(
        &mut self,
        id: &str,
        name: &str,
    ) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        if let Some(folder) = self.folder_mut(id) {
            folder.name = name.to_owned();
        }
    }

    pub fn toggle_folder(
        &mut self,
        id: &str,
    ) {
        if let Some(folder) = self.folder_mut(id) {
            folder.open = !folder.open;
        }
    }

    pub fn remove_folder(
        &mut self,
        id: &str,
    ) {
        let Some(at) = self.position(id) else {
            return;
        };
        let Some(folder) = self.nodes[at].as_folder().cloned() else {
            return;
        };
        let arrows = folder.arrows.iter().map(|arrow| TreeNode::arrow(arrow));
        self.nodes.splice(at..=at, arrows);
    }

    pub fn toggle_children(
        &mut self,
        namespace: &str,
    ) {
        if !self.folded.remove(namespace) {
            self.folded.insert(namespace.to_owned());
        }
    }

    pub fn remove_arrow(
        &mut self,
        namespace: &str,
    ) {
        self.keep_arrows(|arrow| arrow != namespace);
        self.folded.remove(namespace);
    }

    pub(super) fn placed(&self) -> impl Iterator<Item = &str> {
        self.nodes
            .iter()
            .flat_map(|node| match node {
                TreeNode::Arrow { namespace } => std::slice::from_ref(namespace).iter(),
                TreeNode::Folder(folder) => folder.arrows.iter(),
            })
            .map(String::as_str)
    }

    pub(super) fn keep_arrows(
        &mut self,
        keep: impl Fn(&str) -> bool,
    ) {
        self.nodes.retain(|node| match node {
            TreeNode::Arrow { namespace } => keep(namespace),
            TreeNode::Folder(_) => true,
        });
        for folder in self.nodes.iter_mut().filter_map(TreeNode::as_folder_mut) {
            folder.arrows.retain(|arrow| keep(arrow));
        }
    }

    pub(super) fn rename_arrow(
        &mut self,
        from: &str,
        to: &str,
    ) {
        for node in &mut self.nodes {
            let arrows = match node {
                TreeNode::Arrow { namespace } => std::slice::from_mut(namespace),
                TreeNode::Folder(folder) => folder.arrows.as_mut_slice(),
            };
            replace_name(arrows, from, to);
        }
    }

    pub(super) fn folder_mut(
        &mut self,
        id: &str,
    ) -> Option<&mut Folder> {
        self.nodes
            .iter_mut()
            .filter_map(TreeNode::as_folder_mut)
            .find(|folder| folder.id == id)
    }

    pub(super) fn position(
        &self,
        key: &str,
    ) -> Option<usize> {
        self.nodes.iter().position(|node| node.key() == key)
    }
}

fn replace_name(
    arrows: &mut [String],
    from: &str,
    to: &str,
) {
    for arrow in arrows.iter_mut().filter(|arrow| *arrow == from) {
        *arrow = to.to_owned();
    }
}

fn folder_id(number: usize) -> String {
    format!("folder-{number}")
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    pub(crate) fn folder(
        id: &str,
        arrows: &[&str],
    ) -> TreeNode {
        TreeNode::Folder(Folder {
            id: id.into(),
            name: id.to_uppercase(),
            open: true,
            arrows: arrows.iter().map(|arrow| (*arrow).into()).collect(),
        })
    }

    pub(crate) const HOST: &str = "local";

    pub(crate) fn tree(nodes: Vec<TreeNode>) -> LibraryTree {
        LibraryTree {
            nodes,
            ..LibraryTree::empty(HOST)
        }
    }
}

#[cfg(test)]
mod tests {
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
        assert_eq!(LibraryTree::load(&store, HOST), saved);
        assert_eq!(
            LibraryTree::load(&store, "home-lab"),
            LibraryTree::empty("home-lab")
        );
    }

    #[test]
    fn a_tree_that_cannot_be_read_starts_empty() {
        let store = InMemoryKeyValueStore::new();
        store.set(HOST, "{not a tree").unwrap();
        assert_eq!(LibraryTree::load(&store, HOST), LibraryTree::empty(HOST));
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
}
