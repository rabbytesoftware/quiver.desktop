use super::AwaitedLanding;
use crate::extensions::is_listed_alone;
use crate::library::LibraryStore;
use crate::namespace::bare_namespace;
use crate::store::ArrowStore;

#[derive(Debug, Default)]
pub struct AwaitedLandings {
    waiting: Vec<AwaitedLanding>,
}

impl AwaitedLandings {
    pub fn expect(
        &mut self,
        awaited: AwaitedLanding,
    ) {
        self.forget(&awaited.host, &awaited.arrow);
        self.waiting.push(awaited);
    }

    pub fn forget(
        &mut self,
        host: &str,
        arrow: &str,
    ) {
        let bare = bare_namespace(arrow);
        self.waiting.retain(|awaited| {
            let named = bare_namespace(&awaited.arrow);
            awaited.host != host || !named.eq_ignore_ascii_case(bare)
        });
    }

    pub fn land(
        &mut self,
        host: &str,
        arrows: &ArrowStore,
        library: &LibraryStore,
    ) {
        if !library.is_of(host) {
            return;
        }
        self.waiting
            .retain(|awaited| awaited.host != host || awaited.still_waits(arrows, library));
    }
}

impl AwaitedLanding {
    fn still_waits(
        &self,
        arrows: &ArrowStore,
        library: &LibraryStore,
    ) -> bool {
        let Some(row) = arrows.row_of_card(&self.arrow) else {
            let answered = arrows.read_answered_by(&self.host);
            return answered.is_none_or(|read| read <= self.asked_after_read);
        };
        if !is_listed_alone(&arrows.entries(), &row) {
            return false;
        }
        let is_placed = library.store().read(|tree| tree.holds(&row.namespace));
        if is_placed {
            library.edit_of(&self.host, |tree| self.put_into(tree, &row.namespace));
        }
        !is_placed
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::domain::Extends;
    use crate::library::placement::Landing;
    use crate::library::tree::fixtures::{folder, tree, HOST};
    use crate::library::tree::TreeNode;
    use crate::persistence::{ArrowCatalogRecord, InMemoryKeyValueStore};

    const NEW: &str = "github.com/acme/new";
    const ROW: &str = "github.com/acme/new@stable";

    struct Rig {
        arrows: ArrowStore,
        library: LibraryStore,
        landings: AwaitedLandings,
    }

    impl Rig {
        fn waiting() -> Self {
            let library = LibraryStore::new(Arc::new(InMemoryKeyValueStore::new()));
            library.enter(HOST);
            library.edit(|shown| shown.nodes = vec![folder("f", &[])]);
            let mut rig = Self {
                arrows: ArrowStore::default(),
                library,
                landings: AwaitedLandings::default(),
            };
            rig.landings.expect(AwaitedLanding {
                host: HOST.into(),
                arrow: NEW.into(),
                landing: Landing::Into("f".into()),
                asked_after_read: rig.arrows.begin_read(),
            });
            rig
        }

        fn lists(
            &self,
            rows: &[&str],
        ) {
            let record = |row: &&str| ArrowCatalogRecord {
                namespace: (*row).into(),
                ..ArrowCatalogRecord::default()
            };
            let records: Vec<_> = rows.iter().map(record).collect();
            self.arrows.set_catalog(&records);
            let nodes = rows.iter().map(|row| TreeNode::arrow(row));
            self.library.edit(|shown| shown.nodes.extend(nodes));
        }

        fn nodes_after_landing(mut self) -> Vec<TreeNode> {
            self.landings.land(HOST, &self.arrows, &self.library);
            self.library.store().snapshot().nodes
        }
    }

    fn at_the_end() -> Vec<TreeNode> {
        tree(vec![folder("f", &[]), TreeNode::arrow(ROW)]).nodes
    }

    #[test]
    fn an_arrow_lands_when_it_is_listed() {
        let rig = Rig::waiting();
        rig.lists(&[ROW]);
        assert_eq!(rig.nodes_after_landing(), [folder("f", &[ROW])]);
    }

    #[test]
    fn a_read_from_before_the_add_says_nothing() {
        let mut rig = Rig::waiting();
        rig.arrows.answer_read(HOST, 1);
        rig.landings.land(HOST, &rig.arrows, &rig.library);
        rig.lists(&[ROW]);
        assert_eq!(rig.nodes_after_landing(), [folder("f", &[ROW])]);
    }

    #[test]
    fn a_later_read_without_the_arrow_ends_the_wait() {
        let mut rig = Rig::waiting();
        let read = rig.arrows.begin_read();
        rig.arrows.answer_read(HOST, read);
        rig.landings.land(HOST, &rig.arrows, &rig.library);
        rig.lists(&[ROW]);
        assert_eq!(rig.nodes_after_landing(), at_the_end());
    }

    #[test]
    fn a_read_of_another_host_says_nothing() {
        let mut rig = Rig::waiting();
        let read = rig.arrows.begin_read();
        rig.arrows.answer_read("lab", read);
        rig.arrows.reset();
        rig.landings.land(HOST, &rig.arrows, &rig.library);
        rig.arrows.answer_read("lab", read);
        rig.landings.land(HOST, &rig.arrows, &rig.library);
        rig.lists(&[ROW]);
        assert_eq!(rig.nodes_after_landing(), [folder("f", &[ROW])]);
    }

    #[test]
    fn an_extension_that_came_with_its_app_waits_no_longer() {
        const APP: &str = "github.com/acme/app@stable";
        let mut rig = Rig::waiting();
        let with_its_app = ArrowCatalogRecord {
            namespace: ROW.into(),
            parent: Some(APP.into()),
            extends: Some(Extends {
                namespace: "github.com/acme/app".into(),
                extension_type: "theme".into(),
            }),
            ..ArrowCatalogRecord::default()
        };
        let app = ArrowCatalogRecord {
            namespace: APP.into(),
            ..ArrowCatalogRecord::default()
        };
        rig.arrows.set_catalog(&[app, with_its_app]);
        rig.landings.land(HOST, &rig.arrows, &rig.library);
        rig.lists(&[ROW]);
        assert_eq!(rig.nodes_after_landing(), at_the_end());
    }

    #[test]
    fn a_newer_add_in_any_capitals_takes_the_place_of_the_wait() {
        let mut rig = Rig::waiting();
        rig.landings.forget("lab", NEW);
        rig.landings.forget(HOST, "GitHub.com/Acme/New@beta");
        rig.lists(&[ROW]);
        assert_eq!(rig.nodes_after_landing(), at_the_end());
    }
}
