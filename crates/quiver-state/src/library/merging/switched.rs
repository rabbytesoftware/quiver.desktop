use std::collections::{BTreeMap, BTreeSet};

use crate::domain::ArrowEntry;
use crate::library::tree::LibraryTree;
use crate::version_switch::{bare_names, guessed_switch, versions_of};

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

    fn follow_noted(
        &mut self,
        library: &BTreeSet<String>,
        switches: &BTreeMap<String, String>,
    ) {
        let seen = switches
            .iter()
            .filter(|(from, to)| !library.contains(*from) && library.contains(*to));
        for (from, to) in seen {
            self.replace_arrow(from, to);
        }
    }

    fn follow_guess(
        &mut self,
        came: &BTreeSet<String>,
        missing: &BTreeSet<String>,
        bare: &str,
    ) {
        let (missing, came) = (versions_of(missing, bare), versions_of(came, bare));
        if let Some((from, to)) = guessed_switch(&missing, &came) {
            self.replace_arrow(from, to);
        }
    }

    pub(super) fn follow_switches(
        &mut self,
        library: &BTreeSet<String>,
        arrows: &[ArrowEntry],
        switches: &BTreeMap<String, String>,
    ) {
        self.follow_noted(library, switches);
        let known = arrows.iter().map(|arrow| arrow.namespace.clone()).collect();
        let placed = self.placed_arrows();
        let missing = &placed - &known;
        let came = library - &placed;
        for bare in &bare_names(&missing) {
            self.follow_guess(&came, &missing, bare);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::plain;
    use crate::library::merging::CatalogUpdate;
    use crate::library::tree::fixtures::{folder, tree, HOST};
    use crate::library::tree::TreeNode;
    use crate::store::CatalogStatus;

    fn read(
        tree: &mut LibraryTree,
        library: &[&str],
        switches: &[(&str, &str)],
    ) {
        let arrows: Vec<ArrowEntry> = library.iter().map(|arrow| plain(arrow)).collect();
        let switches = switches
            .iter()
            .map(|(from, to)| (String::from(*from), String::from(*to)));
        tree.follow(&CatalogUpdate {
            host: HOST,
            status: CatalogStatus::Ready,
            arrows: &arrows,
            replaced: &[],
            switches: &switches.collect(),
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
        let mut changed = in_folder("app@v1", &["app@v3"]);
        changed.toggle_children("app@v1");
        let mut expected = in_folder("app@v2", &["app@v3"]);
        expected.toggle_children("app@v2");
        read(&mut changed, &["app@v3", "app@v2", "b"], &[]);
        assert_eq!(changed, expected);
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
            read(&mut changed, &library, &[]);
            assert_eq!(changed, expected, "{library:?}");
        }
    }

    #[test]
    fn a_noted_switch_moves_a_version_that_already_had_a_row() {
        let mut changed = in_folder("app@v1", &["app@v2", "app@v3"]);
        changed.toggle_children("app@v2");
        let library = ["app@v2", "app@v3", "b"];
        read(&mut changed, &library, &[("app@v1", "app@v2")]);
        assert_eq!(changed, in_folder("app@v2", &["app@v3"]));
    }

    #[test]
    fn a_noted_switch_moves_nothing_before_the_library_shows_it() {
        let noted = [("app@v1", "app@v2")];
        let mut changed = in_folder("app@v1", &[]);
        read(&mut changed, &["app@v1", "b"], &noted);
        assert_eq!(changed, in_folder("app@v1", &[]));
        read(&mut changed, &["app@v1", "app@v2", "b"], &noted);
        assert_eq!(changed, in_folder("app@v1", &["app@v2"]));
        read(&mut changed, &["app@v2", "b"], &noted);
        assert_eq!(changed, in_folder("app@v2", &[]));
    }
}
