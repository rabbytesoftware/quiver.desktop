mod arrow_row;
mod drop_mark;
mod folder_row;
mod host_lists;
mod list_input;
mod marking;
mod row_job;
mod sidebar_list;
mod sidebar_row;

use crate::domain::{
    is_quiver_own_component, AcceptedType, ArrowEntry, ArrowState, ConnectionStatus,
};
use crate::extensions::extensions_of;
use crate::library::tree::{Folder, TreeNode};
use crate::store::CatalogStatus;

pub use arrow_row::ArrowRow;
pub use drop_mark::DropMark;
pub use folder_row::FolderRow;
pub use host_lists::HostLists;
use list_input::ListInput;
pub use row_job::RowJob;
pub use sidebar_list::SidebarList;
pub use sidebar_row::SidebarRow;

fn build_list(input: &ListInput<'_>) -> SidebarList {
    if input.status == ConnectionStatus::Disconnected {
        return SidebarList {
            is_unreachable: true,
            ..SidebarList::default()
        };
    }
    let rows = input.tree.nodes.iter().filter_map(|node| match node {
        TreeNode::Arrow { namespace } => {
            let row = arrow_row(input, namespace, None)?;
            Some(SidebarRow::Arrow(Box::new(row)))
        }
        TreeNode::Folder(folder) => Some(SidebarRow::Folder(folder_row(input, folder))),
    });
    let rows: Vec<SidebarRow> = rows.collect();
    let is_unreachable = input.catalog == CatalogStatus::Error;
    let is_waited_for = input.catalog == CatalogStatus::Loading && !is_unreachable;
    SidebarList {
        is_unread: is_waited_for && rows.is_empty(),
        rows,
        is_unreachable,
    }
}

fn folder_row(
    input: &ListInput<'_>,
    folder: &Folder,
) -> FolderRow {
    let arrows = folder
        .arrows
        .iter()
        .filter_map(|namespace| arrow_row(input, namespace, Some(&folder.id)));
    FolderRow {
        id: folder.id.clone(),
        name: folder.name.clone(),
        is_open: folder.open,
        arrows: arrows.collect(),
    }
}

fn arrow_row(
    input: &ListInput<'_>,
    namespace: &str,
    folder: Option<&str>,
) -> Option<ArrowRow> {
    let arrow = shown_arrow(input, namespace)?;
    let row = ArrowRow {
        entry: arrow.clone(),
        folder: folder.map(str::to_owned),
        app: None,
        type_label: type_label(arrow, &[]),
        extensions: Vec::new(),
        is_folded: false,
        has_state: has_state(input, arrow),
        job: None,
    };
    let extensions: Vec<ArrowRow> = extensions_of(input.arrows, namespace)
        .into_iter()
        .map(|extension| extension_row(input, &row, extension))
        .collect();
    let is_folded = !extensions.is_empty() && input.tree.folded.contains(namespace);
    Some(ArrowRow {
        extensions,
        is_folded,
        ..row
    })
}

fn shown_arrow<'a>(
    input: &ListInput<'a>,
    namespace: &str,
) -> Option<&'a ArrowEntry> {
    if !input.show_self_components && is_quiver_own_component(namespace) {
        return None;
    }
    input
        .arrows
        .iter()
        .find(|arrow| arrow.namespace == namespace)
}

fn has_state(
    input: &ListInput<'_>,
    arrow: &ArrowEntry,
) -> bool {
    input.catalog == CatalogStatus::Ready || arrow.state != ArrowState::Absent
}

fn extension_row(
    input: &ListInput<'_>,
    app: &ArrowRow,
    extension: ArrowEntry,
) -> ArrowRow {
    ArrowRow {
        folder: app.folder.clone(),
        app: Some(app.entry.namespace.clone()),
        type_label: type_label(&extension, &app.entry.accepts),
        extensions: Vec::new(),
        is_folded: false,
        has_state: has_state(input, &extension),
        job: None,
        entry: extension,
    }
}

fn type_label(
    arrow: &ArrowEntry,
    accepts: &[AcceptedType],
) -> Option<String> {
    let extends = arrow.extends.as_ref()?;
    Some(extends.label_in(accepts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::{extension, plain};
    use crate::library::tree::fixtures::{folder, tree};
    use crate::library::tree::LibraryTree;

    fn app() -> ArrowEntry {
        ArrowEntry {
            accepts: vec![AcceptedType {
                key: "theme".into(),
                label: "Theme".into(),
                plural: "Themes".into(),
            }],
            ..plain("app@v1")
        }
    }

    fn list(
        arrows: &[ArrowEntry],
        tree: &LibraryTree,
        catalog: CatalogStatus,
    ) -> SidebarList {
        build_list(&ListInput {
            arrows,
            tree,
            catalog,
            status: ConnectionStatus::Ready,
            show_self_components: true,
        })
    }

    fn row(arrow: &ArrowEntry) -> ArrowRow {
        ArrowRow {
            entry: arrow.clone(),
            folder: None,
            app: None,
            type_label: None,
            extensions: Vec::new(),
            is_folded: false,
            has_state: true,
            job: None,
        }
    }

    fn arrow_row(row: ArrowRow) -> SidebarRow {
        SidebarRow::Arrow(Box::new(row))
    }

    fn folder_of(
        is_open: bool,
        arrows: Vec<ArrowRow>,
    ) -> FolderRow {
        FolderRow {
            id: "f".into(),
            name: "F".into(),
            is_open,
            arrows,
        }
    }

    #[test]
    fn rows_follow_the_tree_and_an_app_holds_its_extensions() {
        let theme = extension("dark@v1", "app", Some("app@v1"));
        let arrows = [plain("a"), app(), theme.clone()];
        let tree = tree(vec![folder("f", &["app@v1"]), TreeNode::arrow("a")]);
        let of_the_app = ArrowRow {
            folder: Some("f".into()),
            app: Some("app@v1".into()),
            type_label: Some("Theme".into()),
            ..row(&theme)
        };
        let in_the_folder = ArrowRow {
            folder: Some("f".into()),
            extensions: vec![of_the_app],
            ..row(&app())
        };
        let folder = folder_of(true, vec![in_the_folder]);
        assert_eq!(folder.rows_inside(), 2);
        assert_eq!(
            list(&arrows, &tree, CatalogStatus::Ready),
            SidebarList {
                rows: vec![SidebarRow::Folder(folder), arrow_row(row(&plain("a")))],
                is_unreachable: false,
                is_unread: false,
            }
        );
    }

    #[test]
    fn a_folded_app_and_a_closed_folder_keep_what_they_hold() {
        let theme = extension("dark@v1", "app", Some("app@v1"));
        let mut tree = tree(vec![TreeNode::arrow("app@v1"), folder("f", &["a"])]);
        tree.toggle_children("app@v1");
        tree.toggle_folder("f");
        let folded = ArrowRow {
            extensions: vec![ArrowRow {
                app: Some("app@v1".into()),
                type_label: Some("Theme".into()),
                ..row(&theme)
            }],
            is_folded: true,
            ..row(&app())
        };
        let a = ArrowRow {
            folder: Some("f".into()),
            ..row(&plain("a"))
        };
        assert_eq!(
            list(&[app(), theme, plain("a")], &tree, CatalogStatus::Ready).rows,
            [
                arrow_row(folded),
                SidebarRow::Folder(folder_of(false, vec![a]))
            ]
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
        let tree = tree(vec![TreeNode::arrow(&own.namespace)]);
        let rows = |show_self_components| {
            build_list(&ListInput {
                arrows: std::slice::from_ref(&own),
                tree: &tree,
                catalog: CatalogStatus::Ready,
                status: ConnectionStatus::Ready,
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
        for (catalog, is_unreachable) in [
            (CatalogStatus::Error, true),
            (CatalogStatus::Loading, false),
            (CatalogStatus::Ready, false),
        ] {
            assert_eq!(
                list(&[plain("a")], &known, catalog),
                SidebarList {
                    rows: vec![arrow_row(row(&plain("a")))],
                    is_unreachable,
                    is_unread: false,
                },
                "{catalog:?}"
            );
        }
    }

    #[test]
    fn only_a_list_that_was_read_can_be_empty() {
        for (catalog, is_unread, is_empty) in [
            (CatalogStatus::Loading, true, false),
            (CatalogStatus::Error, false, false),
            (CatalogStatus::Ready, false, true),
        ] {
            let list = list(&[], &tree(Vec::new()), catalog);
            let found = (list.is_unread, list.is_empty());
            assert_eq!(found, (is_unread, is_empty), "{catalog:?}");
        }
    }
}
