mod arrow_row;
mod folder_naming;
mod folder_row;
mod glyph;
mod named_row;
mod picture;
mod rows_in_view;
#[cfg(test)]
mod tests;
mod unread;

use gpui::prelude::*;
use gpui::{div, AnyElement, App, Context, Div, SharedString, Stateful, Window};
use quiver_state::i18n::en::{home, sidebar as keys};
use quiver_state::sidebar::{ArrowRow, SidebarRow};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{is_the_holder, Icon, IconName, NoticeRow, RowLook, RowTree, SmallButton, TreeRow};

use self::arrow_row::add_arrow_rows;
use self::folder_row::add_folder_rows;
use self::rows_in_view::{Band, RowsInView};
use super::library::Library;
use super::{empty_place, Sidebar};

pub(super) use self::folder_naming::FolderNaming;
pub(super) use self::named_row::NamedRow;

const TREE: &str = "sidebar.tree";
const BESIDE: &str = "sidebar.beside";
const LIST: &str = "sidebar.list";
const EMPTY: &str = "sidebar.empty";
const NOTICE: &str = "sidebar.notice";
const HALF_A_ROW: f32 = TreeRow::PITCH / 2.0;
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
        .covered(library.is_still.then(|| empty_place(div(), cx)))
        .settled(sidebar.hosts.has_moved);
    list_of(library)
        .child(sidebar.drag.on_tail(rows, &library.scroll))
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
    list_of(library).child(rows.covered(Some(empty_place(div(), cx))).settled(true))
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
    let mut rows = RowsInView::new(&library.scroll, always_drawn(library, cx), window);
    if library.list.is_unreachable {
        rows.add(1, || vec![unreachable(drawn, cx).into_any_element()]);
    }
    if library.list.is_unread {
        rows.add(unread::ROWS, || vec![unread::unread().into_any_element()]);
    }
    if library.list.is_empty() {
        rows.add(1, || vec![empty_slot(drawn, cx).into_any_element()]);
    }
    for row in &library.list.rows {
        add_rows(&mut rows, drawn, row, cx);
    }
    rows.finish()
}

fn always_drawn(
    library: &Library,
    cx: &App,
) -> [Option<Band>; 3] {
    let is_told = usize::from(library.list.is_unreachable);
    let is_empty = usize::from(library.list.is_empty());
    let above = std::iter::repeat_n((false, 1), is_told + is_empty);
    let rows = library.list.rows.iter();
    let rows = above.chain(rows.flat_map(|row| holders_in(row, cx)));
    let (mut top, mut holder) = (0.0, None);
    for (has_the_keyboard, count) in rows {
        let bottom = top + count as f32 * TreeRow::PITCH;
        holder = holder.or(has_the_keyboard.then_some((top, bottom)));
        top = bottom;
    }
    let first = (0.0, TreeRow::PITCH);
    let last = (top - TreeRow::PITCH, top);
    [Some(first), holder, Some(last)].map(|row| row.map(with_the_rows_beside))
}

fn with_the_rows_beside((top, bottom): Band) -> Band {
    (top - HALF_A_ROW, bottom + HALF_A_ROW)
}

fn holders_in(
    row: &SidebarRow,
    cx: &App,
) -> Vec<(bool, usize)> {
    let of_arrow = |arrow: &ArrowRow| (arrow_row::has_the_keyboard(arrow, cx), arrow.rows());
    let folder = match row {
        SidebarRow::Arrow(arrow) => return vec![of_arrow(arrow)],
        SidebarRow::Folder(folder) => folder,
    };
    let inside = folder.arrows.iter().filter(|_| folder.is_open);
    let id = folder_row::row_id(&folder.id).into();
    std::iter::once((is_the_holder(&id, cx), 1))
        .chain(inside.map(of_arrow))
        .collect()
}

fn empty_slot(
    drawn: &Drawn<'_>,
    cx: &Context<Sidebar>,
) -> TreeRow {
    let label = drawn.sidebar.app.read(cx).t(home::FIRST_LAUNCH_SLOT);
    let slot = TreeRow::new(EMPTY, Icon::new(IconName::Books), label.clone())
        .look(RowLook::EmptySlot)
        .child(probe(EMPTY, Kind::Text, label, true, ""));
    match drawn.is_still {
        true => slot,
        false => drawn.sidebar.drag.on_empty_slot(slot),
    }
}

fn add_rows(
    rows: &mut RowsInView,
    drawn: &Drawn<'_>,
    row: &SidebarRow,
    cx: &Context<Sidebar>,
) {
    match row {
        SidebarRow::Folder(folder) => add_folder_rows(rows, drawn, folder, cx),
        SidebarRow::Arrow(arrow) => add_arrow_rows(rows, drawn, arrow, cx),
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
