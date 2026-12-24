mod arrow_row;
mod folder_row;
mod list_input;
mod list_notice;
mod row_children;
mod sidebar_list;
mod sidebar_row;

use crate::domain::is_quiver_own_component;
use crate::library::merging::extensions_under;
use crate::library::tree::{Folder, LibraryTree, TreeNode};
use crate::library::LibraryArrow;
use crate::store::CatalogStatus;

pub use arrow_row::ArrowRow;
pub use folder_row::FolderRow;
pub use list_input::ListInput;
pub use list_notice::ListNotice;
pub use row_children::RowChildren;
pub use sidebar_list::SidebarList;
pub use sidebar_row::SidebarRow;

pub fn build_list(input: &ListInput<'_>) -> SidebarList {
    let rows: Vec<SidebarRow> = input
        .tree
        .nodes
        .iter()
        .flat_map(|node| match node {
            TreeNode::Arrow { namespace } => arrow_rows(input, namespace, None),
            TreeNode::Folder(folder) => folder_rows(input, folder),
        })
        .collect();
    let notice = match input.catalog {
        CatalogStatus::Error => Some(ListNotice::Unreachable),
        CatalogStatus::Loading if rows.is_empty() => Some(ListNotice::Loading),
        CatalogStatus::Loading | CatalogStatus::Ready => None,
    };
    SidebarList { rows, notice }
}

fn folder_rows(
    input: &ListInput<'_>,
    folder: &Folder,
) -> Vec<SidebarRow> {
    let mut rows = vec![SidebarRow::Folder(FolderRow {
        id: folder.id.clone(),
        name: folder.name.clone(),
        open: folder.open,
    })];
    if !folder.open {
        return rows;
    }
    for namespace in &folder.arrows {
        rows.extend(arrow_rows(input, namespace, Some(&folder.id)));
    }
    rows
}

fn arrow_rows(
    input: &ListInput<'_>,
    namespace: &str,
    folder: Option<&str>,
) -> Vec<SidebarRow> {
    let Some(arrow) = shown_arrow(input, namespace) else {
        return Vec::new();
    };
    let extensions = extensions_under(arrow, input.arrows);
    let children = children_of(input.tree, namespace, &extensions);
    let row = ArrowRow {
        entry: arrow.entry.clone(),
        depth: usize::from(folder.is_some()),
        folder: folder.map(str::to_owned),
        app: None,
        type_label: arrow.type_key().map(str::to_owned),
        children,
    };
    let mut rows = vec![SidebarRow::Arrow(Box::new(row.clone()))];
    if children == RowChildren::Shown {
        rows.extend(
            extensions
                .into_iter()
                .map(|child| child_row(&row, arrow, child)),
        );
    }
    rows
}

fn shown_arrow<'a>(
    input: &ListInput<'a>,
    namespace: &str,
) -> Option<&'a LibraryArrow> {
    if !input.show_self_components && is_quiver_own_component(namespace) {
        return None;
    }
    input
        .arrows
        .iter()
        .find(|arrow| arrow.entry.namespace == namespace)
}

fn children_of(
    tree: &LibraryTree,
    namespace: &str,
    extensions: &[&LibraryArrow],
) -> RowChildren {
    if extensions.is_empty() {
        return RowChildren::None;
    }
    if tree.folded.contains(namespace) {
        return RowChildren::Folded;
    }
    RowChildren::Shown
}

fn child_row(
    parent: &ArrowRow,
    app: &LibraryArrow,
    child: &LibraryArrow,
) -> SidebarRow {
    SidebarRow::Arrow(Box::new(ArrowRow {
        entry: child.entry.clone(),
        depth: parent.depth + 1,
        folder: parent.folder.clone(),
        app: Some(parent.entry.namespace.clone()),
        type_label: child.type_label_in(app),
        children: RowChildren::None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::{extension, plain};
    use crate::library::tree::fixtures::{folder, tree};
    use crate::tile::AcceptedType;

    fn app() -> LibraryArrow {
        LibraryArrow {
            accepts: vec![AcceptedType {
                key: "theme".into(),
                label: "Theme".into(),
                plural: "Themes".into(),
            }],
            ..plain("app@v1")
        }
    }

    fn list(
        arrows: &[LibraryArrow],
        tree: &LibraryTree,
        catalog: CatalogStatus,
    ) -> SidebarList {
        build_list(&ListInput {
            arrows,
            tree,
            catalog,
            show_self_components: true,
        })
    }

    fn row(arrow: &LibraryArrow) -> ArrowRow {
        ArrowRow {
            entry: arrow.entry.clone(),
            depth: 0,
            folder: None,
            app: None,
            type_label: None,
            children: RowChildren::None,
        }
    }

    fn folder_row(open: bool) -> SidebarRow {
        SidebarRow::Folder(FolderRow {
            id: "f".into(),
            name: "F".into(),
            open,
        })
    }

    fn arrow_row(row: ArrowRow) -> SidebarRow {
        SidebarRow::Arrow(Box::new(row))
    }

    #[test]
    fn rows_follow_the_tree_and_each_level_steps_in() {
        let theme = extension("dark@v1", "app", Some("app@v1"));
        let arrows = [plain("a"), app(), theme.clone()];
        let tree = tree(vec![folder("f", &["app@v1"]), TreeNode::arrow("a")]);
        let in_folder = ArrowRow {
            depth: 1,
            folder: Some("f".into()),
            children: RowChildren::Shown,
            ..row(&app())
        };
        let child = ArrowRow {
            depth: 2,
            folder: Some("f".into()),
            app: Some("app@v1".into()),
            type_label: Some("Theme".into()),
            ..row(&theme)
        };
        assert_eq!(
            list(&arrows, &tree, CatalogStatus::Ready),
            SidebarList {
                rows: vec![
                    folder_row(true),
                    arrow_row(in_folder),
                    arrow_row(child),
                    arrow_row(row(&plain("a"))),
                ],
                notice: None,
            }
        );
    }

    #[test]
    fn a_folded_row_keeps_its_children_to_itself() {
        let arrows = [app(), extension("dark@v1", "app", Some("app@v1"))];
        let mut tree = tree(vec![TreeNode::arrow("app@v1")]);
        tree.toggle_children("app@v1");
        let folded = ArrowRow {
            children: RowChildren::Folded,
            ..row(&app())
        };
        assert_eq!(
            list(&arrows, &tree, CatalogStatus::Ready).rows,
            [arrow_row(folded)]
        );
    }

    #[test]
    fn a_closed_folder_is_one_row() {
        let mut tree = tree(vec![folder("f", &["a"])]);
        tree.toggle_folder("f");
        assert_eq!(
            list(&[plain("a")], &tree, CatalogStatus::Ready).rows,
            [folder_row(false)]
        );
    }

    #[test]
    fn an_arrow_the_list_no_longer_has_is_skipped() {
        let tree = tree(vec![TreeNode::arrow("gone"), TreeNode::arrow("a")]);
        assert_eq!(
            list(&[plain("a")], &tree, CatalogStatus::Ready).rows,
            [arrow_row(row(&plain("a")))]
        );
    }

    #[test]
    fn quivers_own_arrows_leave_when_they_are_hidden() {
        let own = plain("github.com/rabbytesoftware/quiver.core@v1");
        let tree = tree(vec![TreeNode::arrow(&own.entry.namespace)]);
        let rows = |show_self_components| {
            build_list(&ListInput {
                arrows: std::slice::from_ref(&own),
                tree: &tree,
                catalog: CatalogStatus::Ready,
                show_self_components,
            })
            .rows
        };
        assert_eq!(rows(true), [arrow_row(row(&own))]);
        assert_eq!(rows(false), []);
    }

    #[test]
    fn the_rows_it_knew_stay_when_core_is_away() {
        let known = tree(vec![TreeNode::arrow("a")]);
        let a = arrow_row(row(&plain("a")));
        let nothing = LibraryTree::default();
        for (catalog, tree, rows, notice) in [
            (
                CatalogStatus::Error,
                &known,
                vec![a.clone()],
                Some(ListNotice::Unreachable),
            ),
            (CatalogStatus::Loading, &known, vec![a], None),
            (
                CatalogStatus::Loading,
                &nothing,
                vec![],
                Some(ListNotice::Loading),
            ),
            (
                CatalogStatus::Error,
                &nothing,
                vec![],
                Some(ListNotice::Unreachable),
            ),
            (CatalogStatus::Ready, &nothing, vec![], None),
        ] {
            assert_eq!(
                list(&[plain("a")], tree, catalog),
                SidebarList { rows, notice },
                "{catalog:?}"
            );
        }
    }
}
