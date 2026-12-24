use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::merging::CatalogUpdate;
use super::saving::Saving;
use super::tree::LibraryTree;
use crate::observable::Store;
use crate::persistence::{original_name, RecoverableStore};

const NOTHING_IS_SAVED: &str = "nothing is saved for this host now";

#[derive(Clone)]
pub struct LibraryStore {
    tree: Store<LibraryTree>,
    saved: Arc<dyn RecoverableStore>,
    saving: Arc<Mutex<Saving>>,
    unreadable: Store<bool>,
    unsaved_edits: Store<usize>,
}

impl LibraryStore {
    pub fn new(saved: Arc<dyn RecoverableStore>) -> Self {
        let library = Self {
            tree: Store::new(LibraryTree::empty("")),
            unreadable: Store::new(saved.was_unreadable()),
            saved,
            saving: Arc::default(),
            unsaved_edits: Store::default(),
        };
        library.make_every_host_readable();
        library
    }

    pub fn store(&self) -> &Store<LibraryTree> {
        &self.tree
    }

    pub fn unreadable(&self) -> &Store<bool> {
        &self.unreadable
    }

    pub fn unsaved_edits(&self) -> &Store<usize> {
        &self.unsaved_edits
    }

    pub fn is_of(
        &self,
        host: &str,
    ) -> bool {
        self.tree.read(|tree| tree.host == host)
    }

    pub fn saved_tree(
        &self,
        host: &str,
    ) -> LibraryTree {
        LibraryTree::load(self.saved.as_ref(), host).unwrap_or_else(|error| {
            log::warn!("the library kept of {host} cannot be shown: {error}");
            LibraryTree::empty(host)
        })
    }

    fn saving(&self) -> MutexGuard<'_, Saving> {
        self.saving.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn hosts(&self) -> Vec<String> {
        let mut names = self.saved.keys().unwrap_or_else(|error| {
            log::warn!("the saved libraries: {error}");
            Vec::new()
        });
        names.retain(|name| original_name(name).is_none());
        names
    }

    fn make_every_host_readable(&self) {
        for host in self.hosts() {
            if let Err(error) = self.read(&host) {
                log::error!("the library of {host} stays as it is: {error}");
            }
        }
    }

    fn keep_spare(
        &self,
        host: &str,
    ) {
        if let Err(error) = self.saved.keep_spare(host) {
            log::error!("the backup of the library of {host} is not up to date: {error}");
        }
    }

    fn read(
        &self,
        host: &str,
    ) -> Result<LibraryTree, String> {
        loop {
            let error = match LibraryTree::load(self.saved.as_ref(), host) {
                Ok(tree) => {
                    self.keep_spare(host);
                    return Ok(tree);
                }
                Err(error) => error,
            };
            self.unreadable.set(true);
            let aside = self.saved.set_aside(host)?;
            log::error!("the library of {host} cannot be read and is kept as {aside}: {error}");
        }
    }

    pub fn enter(
        &self,
        host: &str,
    ) {
        let mut saving = self.saving();
        match self.read(host) {
            Ok(tree) => {
                *saving = Saving::On;
                self.tree.set(tree);
            }
            Err(error) => {
                log::error!("nothing is saved for {host}, so it stays as it is: {error}");
                *saving = Saving::Off;
                self.tree.set(LibraryTree::empty(host));
            }
        }
    }

    pub fn follow(
        &self,
        update: &CatalogUpdate<'_>,
    ) {
        if let Err(error) = self.change_and_save(|tree| tree.follow(update)) {
            log::error!("what a catalog changed in the library is not saved: {error}");
        }
    }

    pub fn edit(
        &self,
        change: impl FnOnce(&mut LibraryTree),
    ) {
        if let Err(error) = self.change_and_save(change) {
            log::error!("an edit of the library is not saved: {error}");
            self.unsaved_edits.update(|count| *count += 1);
        }
    }

    pub fn edit_of(
        &self,
        host: &str,
        change: impl FnOnce(&mut LibraryTree),
    ) {
        self.edit(|tree| match tree.host == host {
            true => change(tree),
            false => log::warn!("{host} is no longer the host in use, so its library stays"),
        });
    }

    fn change_and_save(
        &self,
        change: impl FnOnce(&mut LibraryTree),
    ) -> Result<(), String> {
        let saving = self.saving();
        let has_changed = self.tree.update_quiet(|tree| {
            let before = tree.clone();
            change(tree);
            *tree != before
        });
        if !has_changed {
            return Ok(());
        }
        self.tree.notify();
        match *saving {
            Saving::On => self.tree.snapshot().save(self.saved.as_ref()),
            Saving::Off => Err(NOTHING_IS_SAVED.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::domain::ArrowEntry;
    use crate::library::fixtures::plain;
    use crate::library::merging::{LibraryRead, ReplacedRow};
    use crate::library::tree::fixtures::{folder, tree, HOST};
    use crate::library::tree::TreeNode;
    use crate::persistence::{aside_name, InMemoryKeyValueStore, KeyValueStore};
    use crate::store::CatalogStatus;

    #[derive(Default)]
    struct Stuck {
        written: AtomicUsize,
    }

    impl KeyValueStore for Stuck {
        fn get(
            &self,
            key: &str,
        ) -> Result<Option<String>, String> {
            Ok((key == HOST).then(|| "{not a tree".into()))
        }

        fn set(
            &self,
            _: &str,
            _: &str,
        ) -> Result<(), String> {
            self.written.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    impl RecoverableStore for Stuck {
        fn keys(&self) -> Result<Vec<String>, String> {
            Ok(vec![HOST.into()])
        }

        fn keep_spare(
            &self,
            _: &str,
        ) -> Result<(), String> {
            Ok(())
        }

        fn set_aside(
            &self,
            _: &str,
        ) -> Result<String, String> {
            Err("the disk is full".into())
        }

        fn was_unreadable(&self) -> bool {
            false
        }
    }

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
            read: LibraryRead::Complete(&[]),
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
        assert_eq!(LibraryTree::load(rig.saved.as_ref(), HOST), Ok(expected));
    }

    #[test]
    fn an_edit_is_shown_and_saved() {
        let rig = rig(vec![TreeNode::arrow("a")]);
        rig.library.edit(|tree| tree.toggle_children("a"));
        let mut expected = tree(vec![TreeNode::arrow("a")]);
        expected.toggle_children("a");
        assert_eq!(rig.library.store().snapshot(), expected);
        assert_eq!(LibraryTree::load(rig.saved.as_ref(), HOST), Ok(expected));
    }

    #[test]
    fn a_library_that_cannot_be_read_is_kept_beside_the_new_one() {
        let rig = rig(vec![]);
        rig.saved.set(HOST, "{not a tree").unwrap();
        assert!(!rig.library.unreadable().snapshot());
        rig.library.enter(HOST);
        assert!(rig.library.unreadable().snapshot());
        assert_eq!(rig.library.store().snapshot(), LibraryTree::empty(HOST));
        rig.library.follow(&ready(&[plain("a")], &[]));
        assert_eq!(
            LibraryTree::load(rig.saved.as_ref(), HOST),
            Ok(tree(vec![TreeNode::arrow("a")]))
        );
        let aside = rig.saved.get(&aside_name(HOST, |_| false));
        assert_eq!(aside, Ok(Some("{not a tree".into())));
    }

    #[test]
    fn a_library_that_cannot_be_kept_aside_is_never_written_over() {
        let saved = Arc::new(Stuck::default());
        let library = LibraryStore::new(saved.clone());
        library.enter(HOST);
        assert!(library.unreadable().snapshot());
        library.edit(|tree| tree.add_folder("folder-1", "Games"));
        assert_eq!(library.store().read(|tree| tree.folders().count()), 1);
        assert_eq!(saved.written.load(Ordering::SeqCst), 0);
        library.enter("home-lab");
        library.edit(|tree| tree.add_folder("folder-1", "Games"));
        assert_eq!(saved.written.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn every_edit_that_is_not_saved_counts_and_a_catalog_does_not() {
        let library = LibraryStore::new(Arc::new(Stuck::default()));
        library.enter(HOST);
        library.follow(&ready(&[plain("a")], &[]));
        assert_eq!(library.unsaved_edits().snapshot(), 0);
        for count in [1, 2] {
            library.edit(|tree| tree.toggle_children("a"));
            assert_eq!(library.unsaved_edits().snapshot(), count);
        }
        library.edit(|_| {});
        assert_eq!(library.unsaved_edits().snapshot(), 2);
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
