use super::{Dragged, Landing};
use crate::library::tree::LibraryTree;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwaitedLanding {
    pub host: String,
    pub arrow: String,
    pub landing: Landing,
    pub asked_after_read: u64,
}

impl AwaitedLanding {
    pub fn put_into(
        &self,
        tree: &mut LibraryTree,
        row: &str,
    ) {
        let arrow = Dragged::Arrow(row.to_owned());
        if tree.has_place_for(&arrow, &self.landing) {
            tree.drop_at(&arrow, &self.landing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::tree::fixtures::{folder, tree, HOST};
    use crate::library::tree::TreeNode;

    #[test]
    fn a_new_row_leaves_the_end_only_for_a_place_that_is_still_there() {
        let before = || tree(vec![folder("f", &["a"]), TreeNode::arrow("new@v1")]);
        let landed = tree(vec![folder("f", &["a", "new@v1"])]);
        for (landing, expected) in [
            (Landing::Into("f".into()), landed),
            (Landing::Into("gone".into()), before()),
        ] {
            let awaited = AwaitedLanding {
                host: HOST.into(),
                arrow: "new".into(),
                landing,
                asked_after_read: 0,
            };
            let mut changed = before();
            awaited.put_into(&mut changed, "new@v1");
            assert_eq!(changed, expected, "{awaited:?}");
        }
    }
}
