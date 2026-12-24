mod awaited_landing;
mod awaited_landings;
mod dragged;
mod drop_target;
mod landing;

use super::tree::{LibraryTree, TreeNode};

pub use awaited_landing::AwaitedLanding;
pub use awaited_landings::AwaitedLandings;
pub use dragged::Dragged;
pub use drop_target::DropTarget;
pub use landing::Landing;

const HALF: f32 = 0.5;
const FOLDER_EDGE: f32 = 0.2;

pub fn landing_at(
    dragged: &Dragged,
    target: &DropTarget,
    along: f32,
) -> Option<Landing> {
    match (dragged, target) {
        (_, DropTarget::EmptySpace) => Some(Landing::End),
        (Dragged::Folder(_), DropTarget::FolderedRow(_)) => None,
        (Dragged::Folder(id), DropTarget::Folder(over)) if id == over => None,
        (Dragged::Arrow(id), DropTarget::TopRow(over) | DropTarget::FolderedRow(over))
            if id == over =>
        {
            None
        }
        (Dragged::Arrow(_), DropTarget::Folder(over)) => Some(beside_or_into(over, along)),
        (
            _,
            DropTarget::TopRow(over) | DropTarget::FolderedRow(over) | DropTarget::Folder(over),
        ) => Some(beside(over, along)),
    }
}

fn beside(
    over: &str,
    along: f32,
) -> Landing {
    if along < HALF {
        return Landing::Before(over.to_owned());
    }
    Landing::After(over.to_owned())
}

fn beside_or_into(
    folder: &str,
    along: f32,
) -> Landing {
    if along < FOLDER_EDGE {
        return Landing::Before(folder.to_owned());
    }
    if along > 1.0 - FOLDER_EDGE {
        return Landing::After(folder.to_owned());
    }
    Landing::Into(folder.to_owned())
}

impl LibraryTree {
    pub fn has_place_for(
        &self,
        dragged: &Dragged,
        landing: &Landing,
    ) -> bool {
        match (dragged, landing) {
            (_, Landing::End) => true,
            (Dragged::Arrow(_), Landing::Into(id)) => self.folders().any(|folder| &folder.id == id),
            (Dragged::Folder(_), Landing::Into(_)) => false,
            (_, Landing::Before(over) | Landing::After(over)) => {
                let is_foldered = || self.folder_of(over).is_some();
                self.position(over).is_some()
                    || matches!(dragged, Dragged::Arrow(_)) && is_foldered()
            }
        }
    }

    pub fn drop_at(
        &mut self,
        dragged: &Dragged,
        landing: &Landing,
    ) {
        match dragged {
            Dragged::Arrow(namespace) => self.place_arrow(namespace, landing),
            Dragged::Folder(id) => self.move_folder(id, landing),
        }
    }

    fn place_arrow(
        &mut self,
        namespace: &str,
        landing: &Landing,
    ) {
        if matches!(landing, Landing::Before(over) | Landing::After(over) if over == namespace) {
            return;
        }
        self.keep_arrows(|arrow| arrow != namespace);
        let placed = match landing {
            Landing::End => false,
            Landing::Into(folder) => self.put_into(folder, namespace),
            Landing::Before(over) => self.put_beside(over, 0, namespace),
            Landing::After(over) => self.put_beside(over, 1, namespace),
        };
        if !placed {
            self.nodes.push(TreeNode::arrow(namespace));
        }
    }

    fn put_into(
        &mut self,
        id: &str,
        namespace: &str,
    ) -> bool {
        let Some(folder) = self.folder_mut(id) else {
            return false;
        };
        folder.open = true;
        folder.arrows.push(namespace.to_owned());
        true
    }

    fn put_beside(
        &mut self,
        over: &str,
        offset: usize,
        namespace: &str,
    ) -> bool {
        if let Some(at) = self.position(over) {
            self.nodes.insert(at + offset, TreeNode::arrow(namespace));
            return true;
        }
        let Some(id) = self.folder_of(over).map(|folder| folder.id.clone()) else {
            return false;
        };
        self.put_in_folder_beside(&id, over, offset, namespace)
    }

    fn put_in_folder_beside(
        &mut self,
        id: &str,
        over: &str,
        offset: usize,
        namespace: &str,
    ) -> bool {
        let Some(folder) = self.folder_mut(id) else {
            return false;
        };
        let Some(at) = folder.arrows.iter().position(|arrow| arrow == over) else {
            return false;
        };
        folder.arrows.insert(at + offset, namespace.to_owned());
        true
    }

    fn move_folder(
        &mut self,
        id: &str,
        landing: &Landing,
    ) {
        let Some(from) = self.position(id) else {
            return;
        };
        let folder = self.nodes.remove(from);
        let at = match landing {
            Landing::End => Some(self.nodes.len()),
            Landing::Before(over) => self.position(over),
            Landing::After(over) => self.position(over).map(|at| at + 1),
            Landing::Into(_) => None,
        };
        self.nodes.insert(at.unwrap_or(from), folder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::tree::fixtures::{folder, tree};

    fn arrow(id: &str) -> Dragged {
        Dragged::Arrow(id.into())
    }

    fn whole_folder(id: &str) -> Dragged {
        Dragged::Folder(id.into())
    }

    fn before(id: &str) -> Landing {
        Landing::Before(id.into())
    }

    fn after(id: &str) -> Landing {
        Landing::After(id.into())
    }

    fn into(id: &str) -> Landing {
        Landing::Into(id.into())
    }

    fn sample() -> LibraryTree {
        tree(vec![
            TreeNode::arrow("a"),
            folder("f", &["b", "c"]),
            TreeNode::arrow("d"),
        ])
    }

    #[test]
    fn where_the_pointer_is_in_a_row_decides_the_landing() {
        let top = |id: &str| DropTarget::TopRow(id.into());
        let inside = |id: &str| DropTarget::FolderedRow(id.into());
        let over_folder = |id: &str| DropTarget::Folder(id.into());
        let cases = [
            (arrow("a"), top("d"), 0.49, Some(before("d"))),
            (arrow("a"), top("d"), 0.5, Some(after("d"))),
            (arrow("a"), inside("b"), 0.1, Some(before("b"))),
            (arrow("a"), top("a"), 0.1, None),
            (arrow("b"), inside("b"), 0.9, None),
            (arrow("a"), over_folder("f"), 0.19, Some(before("f"))),
            (arrow("a"), over_folder("f"), 0.2, Some(into("f"))),
            (arrow("a"), over_folder("f"), 0.8, Some(into("f"))),
            (arrow("a"), over_folder("f"), 0.81, Some(after("f"))),
            (whole_folder("f"), over_folder("g"), 0.4, Some(before("g"))),
            (whole_folder("f"), over_folder("g"), 0.6, Some(after("g"))),
            (whole_folder("f"), over_folder("f"), 0.6, None),
            (whole_folder("f"), inside("b"), 0.6, None),
            (whole_folder("f"), top("a"), 0.6, Some(after("a"))),
            (arrow("a"), DropTarget::EmptySpace, 0.0, Some(Landing::End)),
        ];
        for (dragged, target, along, expected) in cases {
            assert_eq!(
                landing_at(&dragged, &target, along),
                expected,
                "{dragged:?} over {target:?} at {along}"
            );
        }
    }

    #[test]
    fn a_dropped_arrow_goes_where_the_line_was() {
        let cases = [
            (
                "a",
                after("d"),
                vec![
                    folder("f", &["b", "c"]),
                    TreeNode::arrow("d"),
                    TreeNode::arrow("a"),
                ],
            ),
            (
                "d",
                before("c"),
                vec![TreeNode::arrow("a"), folder("f", &["b", "d", "c"])],
            ),
            (
                "a",
                into("f"),
                vec![folder("f", &["b", "c", "a"]), TreeNode::arrow("d")],
            ),
            (
                "b",
                after("f"),
                vec![
                    TreeNode::arrow("a"),
                    folder("f", &["c"]),
                    TreeNode::arrow("b"),
                    TreeNode::arrow("d"),
                ],
            ),
            (
                "b",
                after("c"),
                vec![
                    TreeNode::arrow("a"),
                    folder("f", &["c", "b"]),
                    TreeNode::arrow("d"),
                ],
            ),
            (
                "new",
                Landing::End,
                vec![
                    TreeNode::arrow("a"),
                    folder("f", &["b", "c"]),
                    TreeNode::arrow("d"),
                    TreeNode::arrow("new"),
                ],
            ),
            (
                "a",
                before("gone"),
                vec![
                    folder("f", &["b", "c"]),
                    TreeNode::arrow("d"),
                    TreeNode::arrow("a"),
                ],
            ),
        ];
        for (dragged, landing, expected) in cases {
            let mut changed = sample();
            changed.drop_at(&arrow(dragged), &landing);
            assert_eq!(changed, tree(expected), "{dragged} {landing:?}");
        }
    }

    #[test]
    fn a_place_that_is_gone_takes_nothing() {
        for (dragged, landing, expected) in [
            (arrow("a"), Landing::End, true),
            (arrow("a"), before("d"), true),
            (arrow("a"), after("b"), true),
            (arrow("a"), into("f"), true),
            (arrow("a"), before("gone"), false),
            (arrow("a"), into("gone"), false),
            (whole_folder("f"), after("d"), true),
            (whole_folder("f"), after("b"), false),
            (whole_folder("f"), into("f"), false),
        ] {
            let has_place = sample().has_place_for(&dragged, &landing);
            assert_eq!(has_place, expected, "{dragged:?} {landing:?}");
        }
    }

    #[test]
    fn an_arrow_dropped_on_itself_stays() {
        let mut changed = sample();
        changed.drop_at(&arrow("b"), &before("b"));
        assert_eq!(changed, sample());
    }

    #[test]
    fn a_closed_folder_opens_when_an_arrow_goes_in() {
        let mut changed = sample();
        changed.toggle_folder("f");
        changed.drop_at(&arrow("a"), &into("f"));
        assert_eq!(
            changed,
            tree(vec![folder("f", &["b", "c", "a"]), TreeNode::arrow("d")])
        );
    }

    #[test]
    fn a_dropped_folder_moves_among_the_top_rows_with_its_arrows() {
        let whole = || folder("f", &["b", "c"]);
        let (a, d) = (TreeNode::arrow("a"), TreeNode::arrow("d"));
        let cases = [
            (before("a"), vec![whole(), a.clone(), d.clone()]),
            (after("d"), vec![a.clone(), d.clone(), whole()]),
            (Landing::End, vec![a.clone(), d.clone(), whole()]),
            (after("b"), vec![a.clone(), whole(), d.clone()]),
            (into("g"), vec![a.clone(), whole(), d.clone()]),
        ];
        for (landing, expected) in cases {
            let mut changed = sample();
            changed.drop_at(&whole_folder("f"), &landing);
            assert_eq!(changed, tree(expected), "{landing:?}");
        }
    }
}
