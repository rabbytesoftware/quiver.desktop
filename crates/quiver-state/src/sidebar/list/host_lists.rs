use super::{build_list, ListInput, SidebarList};
use crate::domain::{ArrowEntry, ConnectionStatus};
use crate::library::LibraryStore;
use crate::persistence::EntityCache;
use crate::store::{rows_without_state, ArrowStore, CatalogStatus};

#[derive(Clone, Copy)]
pub struct HostLists<'a> {
    pub library: &'a LibraryStore,
    pub arrows: &'a ArrowStore,
    pub cache: &'a EntityCache,
    pub status: ConnectionStatus,
    pub show_self_components: bool,
}

impl HostLists<'_> {
    pub fn list_of(
        &self,
        host: &str,
    ) -> SidebarList {
        match self.library.is_of(host) {
            true => self.connected(host),
            false => self.saved(host),
        }
    }

    fn connected(
        &self,
        host: &str,
    ) -> SidebarList {
        let (catalog, read) = self.arrows.with_status();
        let is_unread = read.is_empty() && catalog != CatalogStatus::Ready;
        let arrows = match is_unread {
            true => self.rows_kept_of(host),
            false => read,
        };
        self.library.store().read(|tree| {
            build_list(&ListInput {
                arrows: &arrows,
                tree,
                catalog,
                status: self.status,
                show_self_components: self.show_self_components,
            })
        })
    }

    fn saved(
        &self,
        host: &str,
    ) -> SidebarList {
        build_list(&ListInput {
            arrows: &self.rows_kept_of(host),
            tree: &self.library.saved_tree(host),
            catalog: CatalogStatus::Loading,
            status: ConnectionStatus::Starting,
            show_self_components: self.show_self_components,
        })
    }

    fn rows_kept_of(
        &self,
        host: &str,
    ) -> Vec<ArrowEntry> {
        rows_without_state(&self.cache.arrows_for(host))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::domain::{ArrowState, RuntimeUpdate};
    use crate::library::tree::TreeNode;
    use crate::persistence::{ArrowCatalogRecord, InMemoryKeyValueStore};
    use crate::sidebar::SidebarRow;

    const HERE: &str = "local";
    const LAB: &str = "lab";
    const FOLDER: &str = "f";

    struct Rig {
        library: LibraryStore,
        arrows: ArrowStore,
        cache: EntityCache,
    }

    impl Rig {
        fn new() -> Self {
            let rig = Self {
                library: LibraryStore::new(Arc::new(InMemoryKeyValueStore::new())),
                arrows: ArrowStore::default(),
                cache: EntityCache::in_memory(),
            };
            for (host, arrow) in [(HERE, "a"), (LAB, "b")] {
                rig.cache.upsert(record(host, arrow));
                rig.library.enter(host);
                rig.library.edit(|tree| {
                    tree.add_folder(FOLDER, host);
                    tree.nodes.push(TreeNode::arrow(arrow));
                });
            }
            rig.library.enter(HERE);
            rig
        }

        fn list(
            &self,
            host: &str,
            status: ConnectionStatus,
        ) -> SidebarList {
            let lists = HostLists {
                library: &self.library,
                arrows: &self.arrows,
                cache: &self.cache,
                status,
                show_self_components: true,
            };
            lists.list_of(host)
        }
    }

    fn record(
        host: &str,
        namespace: &str,
    ) -> ArrowCatalogRecord {
        ArrowCatalogRecord {
            connection_id: host.into(),
            namespace: namespace.into(),
            name: namespace.into(),
            ..ArrowCatalogRecord::default()
        }
    }

    fn told(list: &SidebarList) -> Vec<(String, bool)> {
        let row = |row: &SidebarRow| match row {
            SidebarRow::Folder(folder) => (folder.name.clone(), false),
            SidebarRow::Arrow(arrow) => (arrow.entry.name.clone(), arrow.has_state),
        };
        list.rows.iter().map(row).collect()
    }

    fn rows(
        folder: &str,
        arrow: &str,
        has_state: bool,
    ) -> Vec<(String, bool)> {
        vec![(folder.into(), false), (arrow.into(), has_state)]
    }

    #[test]
    fn the_list_of_another_host_is_the_one_that_was_kept_without_states() {
        let rig = Rig::new();
        let before = rig.library.store().snapshot();
        let list = rig.list(LAB, ConnectionStatus::Disconnected);
        assert_eq!(told(&list), rows(LAB, "b", false));
        assert!(!list.is_unreachable, "nobody asked that host yet");
        assert_eq!(rig.library.store().snapshot(), before);
    }

    #[test]
    fn a_host_that_is_away_has_no_rows_and_has_them_all_when_it_is_back() {
        let rig = Rig::new();
        rig.arrows.set_catalog(&[record(HERE, "a")]);
        let before = rig.library.store().snapshot();
        for _ in 0..2 {
            let away = SidebarList {
                is_unreachable: true,
                ..SidebarList::default()
            };
            assert_eq!(rig.list(HERE, ConnectionStatus::Disconnected), away);
            let back = rig.list(HERE, ConnectionStatus::Ready);
            assert_eq!(told(&back), rows(HERE, "a", true));
        }
        assert_eq!(rig.library.store().snapshot(), before);
    }

    #[test]
    fn once_the_host_answered_only_its_answer_counts() {
        let rig = Rig::new();
        rig.arrows.set_catalog(&[record(HERE, "a")]);
        let list = rig.list(HERE, ConnectionStatus::Ready);
        assert_eq!(told(&list), rows(HERE, "a", true));
        rig.arrows.set_catalog(&[]);
        let list = rig.list(HERE, ConnectionStatus::Ready);
        assert_eq!(told(&list), [(HERE.to_owned(), false)]);
    }

    #[test]
    fn a_host_without_a_saved_library_has_a_list_nobody_read() {
        let list = Rig::new().list("new", ConnectionStatus::Ready);
        let unread = SidebarList {
            is_unread: true,
            ..SidebarList::default()
        };
        assert_eq!(list, unread);
    }

    #[test]
    fn a_state_that_came_before_the_catalogue_is_known() {
        let rig = Rig::new();
        rig.arrows.show_rows(&[record(HERE, "a")]);
        let known = |rig: &Rig| told(&rig.list(HERE, ConnectionStatus::Starting));
        assert_eq!(known(&rig), rows(HERE, "a", false));
        rig.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: "a".into(),
            state: ArrowState::Running,
            ..RuntimeUpdate::default()
        });
        assert_eq!(known(&rig), rows(HERE, "a", true));
    }
}
