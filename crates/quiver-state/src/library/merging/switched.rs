use std::collections::BTreeSet;

use super::LibraryRead;
use crate::domain::{ArrowEntry, DownloadJob};
use crate::library::tree::LibraryTree;
use crate::version_switch::{
    bare_names, finished_ids, only_switch, switching, unseen_switch, versions_of,
};

fn undecided(
    missing: &BTreeSet<String>,
    read: LibraryRead<'_>,
) -> BTreeSet<String> {
    let (LibraryRead::Complete(jobs) | LibraryRead::Live(jobs)) = read else {
        return bare_names(missing);
    };
    bare_names(&(missing & &switching(jobs)))
}

impl LibraryTree {
    fn placed_arrows(&self) -> BTreeSet<String> {
        self.placed().map(Into::into).collect()
    }

    pub(super) fn replace_arrow(
        &mut self,
        before: &str,
        now: &str,
    ) {
        if before == now || !self.holds(before) {
            return;
        }
        self.remove_arrow(now);
        self.rename_arrow(before, now);
        if self.folded.remove(before) {
            self.folded.insert(now.into());
        }
    }

    fn follow_finished(
        &mut self,
        library: &BTreeSet<String>,
        jobs: &[DownloadJob],
    ) {
        for job in jobs {
            let (placed, counted) = (self.placed_arrows(), &self.finished_switches);
            if let Some((from, to)) = unseen_switch(&placed, counted, library, job) {
                self.replace_arrow(from, to);
            }
        }
        self.finished_switches = finished_ids(jobs);
    }

    fn follow_only_switch(
        &mut self,
        library: &BTreeSet<String>,
        missing: &BTreeSet<String>,
        bare: &str,
    ) {
        let missing = versions_of(missing, bare);
        let new = versions_of(&(library - &self.placed_arrows()), bare);
        if let Some((from, to)) = only_switch(&missing, &new) {
            self.replace_arrow(from, to);
        }
    }

    pub(super) fn follow_switches(
        &mut self,
        library: &BTreeSet<String>,
        arrows: &[ArrowEntry],
        read: LibraryRead<'_>,
    ) -> BTreeSet<String> {
        if let LibraryRead::Complete(jobs) = read {
            self.follow_finished(library, jobs);
        }
        let known = arrows.iter().map(|arrow| arrow.namespace.clone()).collect();
        let missing = &self.placed_arrows() - &known;
        let undecided = undecided(&missing, read);
        for bare in &bare_names(&missing) - &undecided {
            self.follow_only_switch(library, &missing, &bare);
        }
        undecided
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadStage::{self, Done, Installing};
    use crate::library::fixtures::plain;
    use crate::library::merging::CatalogUpdate;
    use crate::library::tree::fixtures::{counted, folder, tree, HOST};
    use crate::library::tree::TreeNode;
    use crate::store::CatalogStatus;

    fn switch(stage: DownloadStage) -> DownloadJob {
        DownloadJob {
            id: "j".into(),
            namespace: "app@v1".into(),
            switch_to: Some("app@v2".into()),
            stage,
            ..DownloadJob::default()
        }
    }

    fn read(
        tree: &mut LibraryTree,
        library: &[&str],
        read: LibraryRead<'_>,
    ) {
        let arrows: Vec<ArrowEntry> = library.iter().map(|arrow| plain(arrow)).collect();
        tree.follow(&CatalogUpdate {
            host: HOST,
            status: CatalogStatus::Ready,
            arrows: &arrows,
            replaced: &[],
            read,
        });
    }

    fn in_folder(
        arrow: &str,
        beside: &[&str],
    ) -> LibraryTree {
        let mut nodes = vec![folder("f", &[arrow, "b"])];
        nodes.extend(beside.iter().map(|arrow| TreeNode::arrow(arrow)));
        tree(nodes)
    }

    #[test]
    fn the_only_new_version_takes_the_place_and_the_fold_of_the_only_one_that_left() {
        for how in [LibraryRead::Complete(&[]), LibraryRead::Live(&[])] {
            let mut changed = in_folder("app@v1", &["app@v3"]);
            changed.toggle_children("app@v1");
            let mut expected = in_folder("app@v2", &["app@v3"]);
            expected.toggle_children("app@v2");
            read(&mut changed, &["app@v3", "app@v2", "b"], how);
            assert_eq!(changed, expected, "{how:?}");
        }
    }

    #[test]
    fn versions_that_left_without_one_clear_successor_only_leave() {
        for (library, expected) in [
            (vec!["b"], tree(vec![folder("f", &["b"])])),
            (
                vec!["b", "app@v2", "app@v3"],
                tree(vec![
                    folder("f", &["b"]),
                    TreeNode::arrow("app@v2"),
                    TreeNode::arrow("app@v3"),
                ]),
            ),
        ] {
            let mut changed = in_folder("app@v1", &[]);
            read(&mut changed, &library, LibraryRead::Complete(&[]));
            assert_eq!(changed, expected, "{library:?}");
        }
    }

    #[test]
    fn a_finished_switch_moves_a_version_that_already_had_a_row() {
        let mut changed = in_folder("app@v1", &["app@v2", "app@v3"]);
        changed.toggle_children("app@v2");
        let jobs = [switch(Done)];
        let library = ["app@v2", "app@v3", "b"];
        read(&mut changed, &library, LibraryRead::Complete(&jobs));
        assert_eq!(changed, counted(in_folder("app@v2", &["app@v3"])));
    }

    #[test]
    fn a_finished_switch_counts_once() {
        let jobs = [switch(Done)];
        let mut changed = in_folder("app@v1", &["app@v2"]);
        read(&mut changed, &["app@v2", "b"], LibraryRead::Complete(&jobs));
        read(
            &mut changed,
            &["app@v1", "app@v2", "b"],
            LibraryRead::Live(&jobs),
        );
        assert_eq!(changed, counted(in_folder("app@v2", &["app@v1"])));
        read(&mut changed, &["app@v2", "b"], LibraryRead::Complete(&jobs));
        assert_eq!(changed, counted(in_folder("app@v2", &[])));
        read(&mut changed, &["app@v2", "b"], LibraryRead::Complete(&[]));
        assert_eq!(changed, in_folder("app@v2", &[]));
    }

    #[test]
    fn an_arrow_that_left_waits_for_the_queue_and_the_others_do_not() {
        let jobs = [switch(Done)];
        let mut changed = in_folder("app@v1", &["app@v2"]);
        let library = ["app@v2", "b", "new"];
        read(&mut changed, &library, LibraryRead::WithoutQueue);
        assert_eq!(changed, in_folder("app@v1", &["app@v2", "new"]));
        read(&mut changed, &library, LibraryRead::Complete(&jobs));
        assert_eq!(changed, counted(in_folder("app@v2", &["new"])));
    }

    #[test]
    fn an_arrow_keeps_its_row_while_its_switch_is_half_done() {
        let (running, done) = ([switch(Installing)], [switch(Done)]);
        let mut changed = in_folder("app@v1", &[]);
        for how in [LibraryRead::Complete(&running), LibraryRead::Live(&running)] {
            read(&mut changed, &["app@v2", "b"], how);
            assert_eq!(changed, in_folder("app@v1", &[]), "{how:?}");
        }
        read(&mut changed, &["app@v2", "b"], LibraryRead::Complete(&done));
        assert_eq!(changed, counted(in_folder("app@v2", &[])));
    }
}
