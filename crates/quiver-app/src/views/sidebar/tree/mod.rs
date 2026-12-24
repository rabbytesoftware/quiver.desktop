mod arrow_row;
mod folder_naming;
mod folder_row;
mod glyph;
mod picture;
mod rows_in_view;
#[cfg(test)]
mod tests;

use gpui::prelude::*;
use gpui::{div, Context, Div, Window};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::sidebar::SidebarRow;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{NoticeRow, RowTree, SmallButton};

use self::arrow_row::arrow_rows;
use self::folder_row::add_folder_rows;
use self::rows_in_view::RowsInView;
use super::Sidebar;

pub(super) use self::folder_naming::FolderNaming;

const LIST: &str = "sidebar.list";
const NOTICE: &str = "sidebar.notice";
const RETRY: &str = "sidebar.notice.retry";

pub(super) fn tree(
    sidebar: &Sidebar,
    window: &Window,
    cx: &Context<Sidebar>,
) -> Div {
    let library = &sidebar.library;
    let label = sidebar.app.read(cx).t(keys::ARROWS);
    let mut rows = RowsInView::new(&library.scroll, window);
    if library.list.is_unreachable {
        rows.add(1, || vec![unreachable(sidebar, cx).into_any_element()]);
    }
    for row in &library.list.rows {
        add_rows(&mut rows, sidebar, row, cx);
    }
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(RowTree::new("sidebar.tree", &library.scroll, rows.finish()))
        .child(probe(LIST, Kind::Other, label, true, ""))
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
