use super::*;

pub(crate) fn folder(
    id: &str,
    arrows: &[&str],
) -> TreeNode {
    TreeNode::Folder(Folder {
        id: id.into(),
        name: id.to_uppercase(),
        open: true,
        arrows: arrows.iter().map(|arrow| (*arrow).into()).collect(),
    })
}

pub(crate) const HOST: &str = "local";

pub(crate) fn tree(nodes: Vec<TreeNode>) -> LibraryTree {
    LibraryTree {
        nodes,
        ..LibraryTree::empty(HOST)
    }
}

pub(crate) fn counted(tree: LibraryTree) -> LibraryTree {
    LibraryTree {
        finished_switches: BTreeSet::from(["j".to_string()]),
        ..tree
    }
}
