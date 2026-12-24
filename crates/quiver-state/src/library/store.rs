use std::sync::{Arc, Mutex, PoisonError};

use super::merging::CatalogUpdate;
use super::tree::LibraryTree;
use crate::observable::Store;
use crate::persistence::KeyValueStore;

#[derive(Clone)]
pub struct LibraryStore {
    tree: Store<LibraryTree>,
    saved: Arc<dyn KeyValueStore>,
    saving: Arc<Mutex<()>>,
}

impl LibraryStore {
    pub fn new(saved: Arc<dyn KeyValueStore>) -> Self {
        Self {
            tree: Store::new(LibraryTree::empty("")),
            saved,
            saving: Arc::default(),
        }
    }

    pub fn store(&self) -> &Store<LibraryTree> {
        &self.tree
    }

    pub fn is_of(
        &self,
        host: &str,
    ) -> bool {
        self.tree.read(|tree| tree.host == host)
    }

    pub fn enter(
        &self,
        host: &str,
    ) {
        self.tree.set(LibraryTree::load(self.saved.as_ref(), host));
    }

    pub fn follow(
        &self,
        update: &CatalogUpdate<'_>,
    ) {
        let has_changed = self.tree.update_quiet(|tree| {
            let before = tree.clone();
            tree.follow(update);
            *tree != before
        });
        if !has_changed {
            return;
        }
        self.tree.notify();
        self.save();
    }

    fn save(&self) {
        let _one_at_a_time = self.saving.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(error) = self.tree.snapshot().save(self.saved.as_ref()) {
            log::error!("the library of this host could not be saved: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowEntry;
    use crate::library::fixtures::plain;
    use crate::library::merging::ReplacedRow;
    use crate::library::tree::fixtures::{folder, tree, HOST};
    use crate::library::tree::TreeNode;
    use crate::persistence::InMemoryKeyValueStore;
    use crate::store::CatalogStatus;

    struct Rig {
        saved: Arc<InMemoryKeyValueStore>,
        library: LibraryStore,
    }

    fn rig(nodes: Vec<TreeNode>) -> Rig {
        let saved = Arc::new(InMemoryKeyValueStore::new());
        tree(nodes).save(saved.as_ref()).unwrap();
        let library = LibraryStore::new(saved.clone());
        library.enter(HOST);
        Rig { saved, library }
    }

    fn ready<'a>(
        arrows: &'a [ArrowEntry],
        replaced: &'a [ReplacedRow],
    ) -> CatalogUpdate<'a> {
        CatalogUpdate {
            host: HOST,
            status: CatalogStatus::Ready,
            arrows,
            replaced,
        }
    }

    #[test]
    fn what_a_catalog_changed_is_saved_for_that_host() {
        let rig = rig(vec![folder("f", &["a@v1"])]);
        rig.library.follow(&ready(
            &[plain("a@v2"), plain("b")],
            &[ReplacedRow {
                before: "a@v1".into(),
                now: "a@v2".into(),
            }],
        ));
        let expected = tree(vec![folder("f", &["a@v2"]), TreeNode::arrow("b")]);
        assert_eq!(rig.library.store().snapshot(), expected);
        assert_eq!(LibraryTree::load(rig.saved.as_ref(), HOST), expected);
    }

    #[test]
    fn a_catalog_that_changes_nothing_wakes_nobody() {
        let rig = rig(vec![TreeNode::arrow("a")]);
        let before = rig.library.store().revision();
        rig.library.follow(&ready(&[plain("a")], &[]));
        assert_eq!(rig.library.store().revision(), before);
    }

    #[test]
    fn each_host_brings_its_own_tree() {
        let rig = rig(vec![TreeNode::arrow("a")]);
        rig.library.enter("home-lab");
        assert_eq!(
            rig.library.store().snapshot(),
            LibraryTree::empty("home-lab")
        );
        for (host, expected) in [("home-lab", true), (HOST, false)] {
            assert_eq!(rig.library.is_of(host), expected, "{host}");
        }
    }
}
