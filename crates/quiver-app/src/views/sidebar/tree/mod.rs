mod arrow_row;
mod folder_naming;
mod folder_row;
mod glyph;
mod named_row;
mod picture;
mod rows_in_view;
#[cfg(test)]
mod tests;

use gpui::prelude::*;
use gpui::{div, AnyElement, Context, Div, Window};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::sidebar::SidebarRow;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{NoticeRow, RowTree, SmallButton};

use self::arrow_row::arrow_rows;
use self::folder_row::add_folder_rows;
use self::rows_in_view::RowsInView;
use super::library::Library;
use super::Sidebar;

pub(super) use self::folder_naming::FolderNaming;
pub(super) use self::named_row::NamedRow;

const TREE: &str = "sidebar.tree";
const LIST: &str = "sidebar.list";
const NOTICE: &str = "sidebar.notice";
const RETRY: &str = "sidebar.notice.retry";

pub(super) fn tree(
    sidebar: &Sidebar,
    window: &Window,
    cx: &Context<Sidebar>,
) -> Div {
    let label = sidebar.app.read(cx).t(keys::ARROWS);
    let rows = RowTree::new(
        TREE,
        &sidebar.library.scroll,
        rows_of(sidebar, &sidebar.library, window, cx),
    );
    div()
        .relative()
        .size_full()
        .child(rows.pulled(sidebar.hosts.pulled))
        .child(probe(LIST, Kind::Other, label, true, ""))
}

pub(super) fn leaving_tree(
    sidebar: &Sidebar,
    library: &Library,
    window: &Window,
    cx: &Context<Sidebar>,
) -> RowTree {
    let rows = rows_of(sidebar, library, window, cx);
    RowTree::new(TREE, &library.scroll, rows).still(true)
}

fn rows_of(
    sidebar: &Sidebar,
    library: &Library,
    window: &Window,
    cx: &Context<Sidebar>,
) -> Vec<AnyElement> {
    let mut rows = RowsInView::new(&library.scroll, window);
    if library.list.is_unreachable {
        rows.add(1, || vec![unreachable(sidebar, cx).into_any_element()]);
    }
    for row in &library.list.rows {
        add_rows(&mut rows, sidebar, row, cx);
    }
    rows.finish()
}

fn add_rows(
    rows: &mut RowsInView,
    sidebar: &Sidebar,
    row: &SidebarRow,
    cx: &Context<Sidebar>,
) {
    match row {
        SidebarRow::Folder(folder) => add_folder_rows(rows, sidebar, folder, cx),
        SidebarRow::Arrow(arrow) => rows.add(arrow.rows(), || arrow_rows(sidebar, arrow, cx)),
    }
}

fn unreachable(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Div {
    let app = sidebar.app.read(cx);
    let text = app.t(keys::UNREACHABLE);
    let arrows = app.services.arrows.clone();
    let retry = SmallButton::new(RETRY, app.t(keys::RETRY), move |_, _| {
        arrows.refresh_catalog();
    });
    div()
        .relative()
        .child(NoticeRow::new(text.clone()).action(retry))
        .child(probe(NOTICE, Kind::Text, text, true, ""))
}
