use gpui::prelude::*;
use gpui::{ClickEvent, Context, KeyDownEvent, SharedString};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::library::placement::Dragged;
use quiver_state::sidebar::FolderRow;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    Icon, IconName, RowField, RowFold, RowLook, SmallButton, SmallButtonLook, TreeRow,
};

use super::super::menus::MenuSubject;
use super::super::Sidebar;
use super::arrow_row::arrow_rows;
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
    rows.add(1, || vec![folder_row(drawn, folder, cx).into_any_element()]);
    let mut inside = rows.inside();
    for arrow in &folder.arrows {
        inside.add(arrow.rows(), || arrow_rows(drawn, arrow, cx));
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
    match drawn.is_still {
        true => rows.add_fold(shown, fold),
        false => {
            let holder = Dragged::Folder(folder.id.clone());
            rows.add_fold(shown, drawn.sidebar.drag.on_fold(fold, &holder));
        }
    }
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
    let row = match naming.filter(|naming| naming.folder == folder.id) {
        Some(naming) => named_row(drawn.sidebar, naming, cx),
        None => {
            let row = shown_row(drawn.sidebar, folder, cx);
            drawn.sidebar.carry_folder(row, folder, icon_of(folder), cx)
        }
    };
    drawn.sidebar.drag.on_folder(row, folder)
}

fn row_id(folder: &str) -> SharedString {
    format!("sidebar.folder.{folder}").into()
}

fn icon_of(folder: &FolderRow) -> IconName {
    match folder.is_open {
        true => IconName::FolderOpen,
        false => IconName::Folder,
    }
}

fn shown_row(
    sidebar: &Sidebar,
    folder: &FolderRow,
    cx: &Context<Sidebar>,
) -> TreeRow {
    let state = match folder.is_open {
        true => "open",
        false => "closed",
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
    let look = sidebar.drag.look_of_folder(&folder.id, look);
    let named = sidebar.named_row.as_ref();
    let named = named.filter(|row| row.folder == folder.id);
    let (view, menu_folder) = (cx.entity(), folder.id.clone());
    let selector = row_id(&folder.id);
    TreeRow::new(
        selector.clone(),
        Icon::new(icon_of(folder)),
        folder.name.clone(),
    )
    .look(look)
    .focus_through(named.map(|row| row.focus.clone()))
    .capture_key_up(cx.listener(|sidebar, _, _, cx| sidebar.key_let_go(cx)))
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
