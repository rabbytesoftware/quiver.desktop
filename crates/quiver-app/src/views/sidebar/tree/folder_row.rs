use gpui::prelude::*;
use gpui::{ClickEvent, Context, KeyDownEvent, SharedString};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::sidebar::FolderRow;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    is_the_holder, Icon, IconName, RowField, RowFold, RowLook, SmallButton, SmallButtonLook,
    TreeRow,
};

use super::super::menus::MenuSubject;
use super::super::Sidebar;
use super::arrow_row::add_arrow_rows;
use super::folder_naming::FolderNaming;
use super::rows_in_view::RowsInView;
use super::Drawn;
use crate::views::menus::AsksForMenu;

const RENAMING_CLICK: usize = 2;
const FIELD: &str = "sidebar.folder.name";
const LEAVES: &str = "escape";
const REMOVE: &str = "sidebar.folder.remove";

pub(super) fn add_folder_rows(
    rows: &mut RowsInView,
    drawn: &Drawn<'_>,
    folder: &FolderRow,
    cx: &Context<Sidebar>,
) {
    let row = || vec![folder_row(drawn, folder, cx).into_any_element()];
    match is_the_holder(&row_id(&folder.id).into(), cx) {
        true => rows.add_whether_in_view_or_not(1, row),
        false => rows.add(1, row),
    }
    let mut inside = rows.inside();
    for arrow in &folder.arrows {
        add_arrow_rows(&mut inside, drawn, arrow, cx);
    }
    let shown = match folder.is_open {
        true => folder.rows_inside(),
        false => 0,
    };
    let fold = RowFold::new(
        SharedString::from(format!("sidebar.fold.{}", folder.id)),
        folder.is_open,
        folder.rows_inside(),
        inside.finish(),
    );
    rows.add_fold(shown, fold);
}

fn folder_row(
    drawn: &Drawn<'_>,
    folder: &FolderRow,
    cx: &Context<Sidebar>,
) -> TreeRow {
    if drawn.is_still {
        return shown_row(drawn.sidebar, folder, cx).still(true);
    }
    let naming = drawn.sidebar.naming.as_ref();
    match naming.filter(|naming| naming.folder == folder.id) {
        Some(naming) => named_row(drawn.sidebar, naming, cx),
        None => shown_row(drawn.sidebar, folder, cx),
    }
}

fn row_id(folder: &str) -> SharedString {
    format!("sidebar.folder.{folder}").into()
}

fn shown_row(
    sidebar: &Sidebar,
    folder: &FolderRow,
    cx: &Context<Sidebar>,
) -> TreeRow {
    let (icon, state) = match folder.is_open {
        true => (IconName::FolderOpen, "open"),
        false => (IconName::Folder, "closed"),
    };
    let id = folder.id.clone();
    let press = cx.listener(move |sidebar, event: &ClickEvent, window, cx| {
        sidebar.edit_library(|tree| tree.toggle_folder(&id), cx);
        if event.click_count() == RENAMING_CLICK {
            sidebar.name_folder(&id, window, cx);
        }
    });
    let subject = MenuSubject::Folder(folder.id.clone());
    let look = match sidebar.menu_open_on == Some(subject) {
        true => RowLook::Open,
        false => RowLook::Plain,
    };
    let named = sidebar.named_row.as_ref();
    let named = named.filter(|row| row.folder == folder.id);
    let (view, menu_folder) = (cx.entity(), folder.id.clone());
    let selector = row_id(&folder.id);
    TreeRow::new(selector.clone(), Icon::new(icon), folder.name.clone())
        .look(look)
        .focus_through(named.map(|row| row.focus.clone()))
        .on_click(press)
        .on_menu(move |place, window, cx| {
            let folder = menu_folder.clone();
            view.update(cx, |sidebar, cx| {
                sidebar.open_folder_menu(folder, place, window, cx)
            });
        })
        .child(probe(
            selector,
            Kind::Button,
            folder.name.clone(),
            true,
            state,
        ))
}

fn named_row(
    sidebar: &Sidebar,
    naming: &FolderNaming,
    cx: &Context<Sidebar>,
) -> TreeRow {
    let app = sidebar.app.read(cx);
    let field = RowField::new(FIELD, app.t(keys::FOLDER_NAME), &naming.input);
    let (view, id) = (cx.entity(), naming.folder.clone());
    let remove = SmallButton::new(REMOVE, app.t(keys::MENU_REMOVE_FOLDER), move |_, cx| {
        view.update(cx, |sidebar, cx| sidebar.remove_folder(&id, cx));
    });
    TreeRow::new(
        row_id(&naming.folder),
        Icon::new(IconName::FolderOpen),
        field,
    )
    .look(RowLook::Editing)
    .trailing(remove.icon(IconName::Trash).look(SmallButtonLook::Danger))
    .on_key_down(cx.listener(|sidebar, event: &KeyDownEvent, window, cx| {
        if event.keystroke.key == LEAVES {
            sidebar.finish_naming_at_its_row(window, cx);
        }
    }))
}
