#[cfg(test)]
pub(crate) mod fixtures;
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
    #[serde(default)]
    pub(super) finished_switches: BTreeSet<String>,
}

impl LibraryTree {
    pub fn empty(host: &str) -> Self {
        Self {
            host: host.to_owned(),
            nodes: Vec::new(),
            folded: BTreeSet::new(),
            finished_switches: BTreeSet::new(),
        }
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn load(
        store: &dyn KeyValueStore,
        host: &str,
    ) -> Result<Self, String> {
        let Some(saved) = store.get(host)? else {
            return Ok(Self::empty(host));
        };
        let read: Self = serde_json::from_str(&saved).map_err(|error| error.to_string())?;
        Ok(Self {
            host: host.to_owned(),
            ..read
        })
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
mod tests;
