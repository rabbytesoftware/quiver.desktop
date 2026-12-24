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
use gpui::{div, AnyElement, Context, Div, SharedString, Stateful, Window};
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
const BESIDE: &str = "sidebar.beside";
const LIST: &str = "sidebar.list";
const NOTICE: &str = "sidebar.notice";
const RETRY: &str = "sidebar.notice.retry";

pub(super) struct Drawn<'a> {
    pub sidebar: &'a Sidebar,
    pub is_still: bool,
}

pub(super) fn tree(
    sidebar: &Sidebar,
    window: &Window,
    cx: &Context<Sidebar>,
) -> Stateful<Div> {
    let (library, label) = (&sidebar.library, sidebar.app.read(cx).t(keys::ARROWS));
    let drawn = Drawn {
        sidebar,
        is_still: library.is_still,
    };
    let rows = RowTree::new(TREE, &library.scroll, rows_of(&drawn, library, window, cx))
        .pulled(sidebar.hosts.pulled)
        .still(library.is_still)
        .settled(sidebar.hosts.has_moved);
    list_of(library)
        .child(rows)
        .child(probe(LIST, Kind::Other, label, true, ""))
}

pub(super) fn still_tree(
    sidebar: &Sidebar,
    library: &Library,
    window: &Window,
    cx: &Context<Sidebar>,
) -> Stateful<Div> {
    let drawn = Drawn {
        sidebar,
        is_still: true,
    };
    let rows = rows_of(&drawn, library, window, cx);
    let rows = RowTree::new(BESIDE, &library.scroll, rows);
    list_of(library).child(rows.still(true).settled(true))
}

fn list_of(library: &Library) -> Stateful<Div> {
    let id = SharedString::from(format!("sidebar.list.{}", library.host()));
    div().id(id).relative().size_full()
}

fn rows_of(
    drawn: &Drawn<'_>,
    library: &Library,
    window: &Window,
    cx: &Context<Sidebar>,
) -> Vec<AnyElement> {
    let mut rows = RowsInView::new(&library.scroll, window);
    if library.list.is_unreachable {
        rows.add(1, || vec![unreachable(drawn, cx).into_any_element()]);
    }
    for row in &library.list.rows {
        add_rows(&mut rows, drawn, row, cx);
    }
    rows.finish()
}

fn add_rows(
    rows: &mut RowsInView,
    drawn: &Drawn<'_>,
    row: &SidebarRow,
    cx: &Context<Sidebar>,
) {
    match row {
        SidebarRow::Folder(folder) => add_folder_rows(rows, drawn, folder, cx),
        SidebarRow::Arrow(arrow) => rows.add(arrow.rows(), || arrow_rows(drawn, arrow, cx)),
    }
}

fn unreachable(
    drawn: &Drawn<'_>,
    cx: &Context<Sidebar>,
) -> Div {
    let model = &drawn.sidebar.app;
    let (text, label) = (
        model.read(cx).t(keys::UNREACHABLE),
        model.read(cx).t(keys::RETRY),
    );
    let app = model.clone();
    let retry = SmallButton::new(RETRY, label, move |_, cx| {
        app.update(cx, |app, cx| app.retry_host(cx));
    });
    div()
        .relative()
        .child(NoticeRow::new(text.clone()).action(retry.still(drawn.is_still)))
        .child(probe(NOTICE, Kind::Text, text, true, ""))
}
