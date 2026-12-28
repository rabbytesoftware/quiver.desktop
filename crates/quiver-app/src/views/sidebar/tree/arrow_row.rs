use gpui::prelude::*;
use gpui::{AnyElement, App, Context, SharedString};
use quiver_state::i18n::en::sidebar as keys;
use quiver_state::i18n::Params;
use quiver_state::library::placement::Dragged;
use quiver_state::namespace::bare_namespace;
use quiver_state::sidebar::ArrowRow;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{is_the_holder, RowButton, RowFold, RowLook, TreeRow};

use super::super::menus::MenuSubject;
use super::super::Sidebar;
use super::glyph::glyph;
use super::picture::picture;
use super::rows_in_view::RowsInView;
use super::Drawn;
use crate::model::Route;
use crate::views::menus::AsksForMenu;
use crate::views::row_note::row_note;

const NAME: &str = "name";

pub(super) fn add_arrow_rows(
    rows: &mut RowsInView,
    drawn: &Drawn<'_>,
    arrow: &ArrowRow,
    cx: &Context<Sidebar>,
) {
    rows.add(arrow.rows(), || arrow_rows(drawn, arrow, cx));
}

pub(super) fn has_the_keyboard(
    arrow: &ArrowRow,
    cx: &App,
) -> bool {
    let mut own = std::iter::once(arrow).chain(&arrow.extensions);
    own.any(|row| is_the_holder(&row_id(&row.entry.namespace).into(), cx))
}

fn row_id(namespace: &str) -> SharedString {
    format!("sidebar.row.{namespace}").into()
}

fn arrow_rows(
    drawn: &Drawn<'_>,
    arrow: &ArrowRow,
    cx: &Context<Sidebar>,
) -> Vec<AnyElement> {
    let row = arrow_row(drawn, arrow, cx).into_any_element();
    if arrow.extensions.is_empty() {
        return vec![row];
    }
    let extensions = arrow
        .extensions
        .iter()
        .map(|extension| arrow_row(drawn, extension, cx).into_any_element())
        .collect();
    let fold = RowFold::new(
        SharedString::from(format!("sidebar.fold.{}", arrow.entry.namespace)),
        !arrow.is_folded,
        arrow.extensions.len(),
        extensions,
    );
    let fold = match drawn.is_still {
        true => fold.into_any_element(),
        false => {
            let holder = Dragged::Arrow(arrow.entry.namespace.clone());
            let drag = &drawn.sidebar.drag;
            drag.on_fold(fold, &holder).into_any_element()
        }
    };
    vec![row, fold]
}

fn arrow_row(
    drawn: &Drawn<'_>,
    arrow: &ArrowRow,
    cx: &Context<Sidebar>,
) -> TreeRow {
    let sidebar = drawn.sidebar;
    let entry = &arrow.entry;
    let bare = bare_namespace(&entry.namespace);
    let is_selected = sidebar.library.open_arrow.as_ref() == Some(&entry.namespace);
    let subject = MenuSubject::Arrow(entry.namespace.clone());
    let look = match (is_selected, sidebar.menu_open_on == Some(subject)) {
        (true, _) => RowLook::Selected,
        (false, true) => RowLook::Open,
        (false, false) => RowLook::Plain,
    };
    let at_rest = is_selected.then(|| arrow.line_at_rest());
    let line = arrow
        .line_at_work(&sidebar.app.read(cx).translator)
        .or(at_rest);
    let state = match is_selected {
        true => "selected",
        false => "",
    };
    let (view, menu_row) = (cx.entity(), arrow.clone());
    let (app, page) = (sidebar.app.clone(), Route::arrow(&entry.namespace));
    let row = TreeRow::new(row_id(&entry.namespace), picture(entry), entry.name.clone());
    let row = row
        .look(look)
        .note(line.map(row_note))
        .dimmed(arrow.is_dim())
        .still(drawn.is_still)
        .mark(glyph(arrow, cx))
        .on_click(move |_, _, cx| app.update(cx, |model, cx| model.navigate(page.clone(), cx)))
        .on_menu(move |place, window, cx| {
            let row = menu_row.clone();
            view.update(cx, |sidebar, cx| {
                sidebar.open_arrow_menu(row, place, window, cx)
            });
        })
        .child(probe(
            format!("sidebar.row.{bare}"),
            Kind::Button,
            entry.name.clone(),
            true,
            state,
        ));
    let row = match drawn.is_still {
        true => row,
        false => {
            let row = sidebar.carry_arrow(row, arrow, picture(entry), cx);
            sidebar.drag.on_arrow(row, arrow)
        }
    };
    match arrow.extensions.is_empty() {
        true => row,
        false => row.trailing(caret(sidebar, arrow, cx).on_a_row(look)),
    }
}

fn caret(
    sidebar: &Sidebar,
    arrow: &ArrowRow,
    cx: &Context<Sidebar>,
) -> RowButton {
    let namespace = arrow.entry.namespace.clone();
    let app = sidebar.app.read(cx);
    let label = app.translator.t_with(
        keys::FOLD_EXTENSIONS,
        &Params::new().with(NAME, arrow.entry.name.clone()),
    );
    let view = cx.entity();
    RowButton::caret(
        SharedString::from(format!("sidebar.caret.{namespace}")),
        label,
        !arrow.is_folded,
    )
    .on_click(move |_, _, cx| {
        let sidebar = view.read(cx);
        sidebar.edit_library(|tree| tree.toggle_children(&namespace), cx);
    })
}
