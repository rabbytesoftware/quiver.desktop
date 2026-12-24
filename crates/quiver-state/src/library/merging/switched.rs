use std::collections::BTreeSet;

use super::LibraryRead;
use crate::domain::{ArrowEntry, DownloadJob};
use crate::library::tree::LibraryTree;
use crate::version_switch::{
    bare_names, finished_ids, guessed_switch, shown_ids, switching, unseen_switch, versions_of,
};

fn undecided(
    missing: &BTreeSet<String>,
    read: LibraryRead<'_>,
) -> BTreeSet<String> {
    match read {
        LibraryRead::WithoutQueue => bare_names(missing),
        LibraryRead::Complete(jobs) | LibraryRead::Live(jobs) => {
            bare_names(&(missing & &switching(jobs)))
        }
    }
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
    }

    fn count_finished(
        &mut self,
        library: &BTreeSet<String>,
        read: LibraryRead<'_>,
    ) {
        self.finished_switches = match read {
            LibraryRead::WithoutQueue => return,
            LibraryRead::Complete(jobs) => finished_ids(jobs),
            LibraryRead::Live(jobs) => {
                &(&self.finished_switches & &finished_ids(jobs)) | &shown_ids(library, jobs)
            }
        };
    }

    fn follow_guess(
        &mut self,
        came: &BTreeSet<String>,
        missing: &BTreeSet<String>,
        jobs: &[DownloadJob],
        bare: &str,
    ) {
        let (missing, came) = (versions_of(missing, bare), versions_of(came, bare));
        if let Some((from, to)) = guessed_switch(&missing, &came, jobs) {
            self.replace_arrow(from, to);
        }
    }

    pub(super) fn follow_switches(
        &mut self,
        library: &BTreeSet<String>,
        arrows: &[ArrowEntry],
        read: LibraryRead<'_>,
    ) -> BTreeSet<String> {
        self.follow_finished(library, read.jobs());
        self.count_finished(library, read);
        let known = arrows.iter().map(|arrow| arrow.namespace.clone()).collect();
        let placed = self.placed_arrows();
        let missing = &placed - &known;
        let came = library - &placed;
        let undecided = undecided(&missing, read);
        for bare in &bare_names(&missing) - &undecided {
            self.follow_guess(&came, &missing, read.jobs(), &bare);
        }
        undecided
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadStage::{self, Done, Installing};
    use crate::domain::DownloadVerb;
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

    #[test]
    fn a_switch_seen_live_counts_at_once() {
        let jobs = [switch(Done)];
        let mut changed = in_folder("app@v2", &[]);
        read(&mut changed, &["app@v2", "b"], LibraryRead::Live(&jobs));
        assert_eq!(changed, counted(in_folder("app@v2", &[])));
        let both = ["app@v2", "app@v1", "b"];
        read(&mut changed, &both, LibraryRead::Live(&jobs));
        read(&mut changed, &["app@v2", "b"], LibraryRead::Complete(&jobs));
        assert_eq!(changed, counted(in_folder("app@v2", &[])));
    }

    #[test]
    fn a_version_that_was_installed_takes_nobodys_place() {
        let jobs = [DownloadJob {
            verb: DownloadVerb::Install,
            namespace: "app@v2".into(),
            switch_to: None,
            ..switch(Done)
        }];
        for how in [LibraryRead::Complete(&jobs), LibraryRead::Live(&jobs)] {
            let mut changed = in_folder("app@v1", &[]);
            read(&mut changed, &["app@v2", "b"], how);
            let expected = vec![folder("f", &["b"]), TreeNode::arrow("app@v2")];
            assert_eq!(changed, tree(expected), "{how:?}");
        }
    }
}
