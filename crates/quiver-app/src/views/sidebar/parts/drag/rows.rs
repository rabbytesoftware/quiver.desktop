use gpui::prelude::*;
use gpui::{div, Context, Div, SharedString};
use quiver_state::library::placement::{Dragged, DropTarget};
use quiver_state::sidebar::{ArrowRow, DropMark, FolderRow};
use quiver_ui::{ArrowIcon, DropLine, IconName, RowFold, RowLook, RowTree, TreeRow};

use super::{Carried, CarriedFolder, Drag};
use crate::views::carried_arrow::CarriedArrow;
use crate::views::sidebar::Sidebar;

const TOP: f32 = 0.0;

impl Drag {
    pub fn on_arrow(
        &self,
        row: TreeRow,
        arrow: &ArrowRow,
    ) -> TreeRow {
        let namespace = &arrow.entry.namespace;
        self.marked(row, namespace)
            .dragged(self.is_lifted(&Dragged::Arrow(namespace.clone())))
            .child(
                self.places
                    .note_row(arrow.drop_target(), arrow.earliest_landing()),
            )
    }

    pub fn on_folder(
        &self,
        row: TreeRow,
        folder: &FolderRow,
    ) -> TreeRow {
        self.marked(row, &folder.id)
            .dragged(self.is_lifted(&Dragged::Folder(folder.id.clone())))
            .child(self.places.note_row(folder.drop_target(), TOP))
    }

    pub fn on_fold_of_folder(
        &self,
        fold: RowFold,
        folder: &str,
    ) -> Div {
        let is_dragged = self.is_lifted(&Dragged::Folder(folder.to_owned()));
        self.after_fold(fold.dragged(is_dragged), folder)
    }

    pub fn after_fold(
        &self,
        fold: RowFold,
        key: &str,
    ) -> Div {
        let is_marked = self.mark == Some(DropMark::AfterFold(key.to_owned()));
        let line = is_marked.then(|| div().relative().child(DropLine::between_rows()));
        div()
            .flex()
            .flex_none()
            .flex_col()
            .child(fold)
            .children(line)
    }

    pub fn on_empty_slot(
        &self,
        slot: TreeRow,
    ) -> TreeRow {
        slot.child(self.places.note_row(DropTarget::EmptySpace, TOP))
    }

    pub fn on_tail(
        &self,
        rows: RowTree,
    ) -> RowTree {
        let rows = rows.tail(self.places.note_tail());
        match self.mark {
            Some(DropMark::AfterTheRows) => rows.tail(DropLine::after_the_last_row()),
            _ => rows,
        }
    }

    pub fn look_of_folder(
        &self,
        folder: &str,
        look: RowLook,
    ) -> RowLook {
        match &self.mark {
            Some(DropMark::Into(over)) if over == folder => RowLook::Nesting,
            _ => look,
        }
    }

    fn marked(
        &self,
        row: TreeRow,
        key: &str,
    ) -> TreeRow {
        match &self.mark {
            Some(DropMark::Above(over)) => row.marked_above(over == key),
            Some(DropMark::Below(over)) => row.marked_below(over == key),
            _ => row,
        }
    }
}

impl Sidebar {
    pub(in crate::views::sidebar) fn carry_arrow(
        &self,
        row: TreeRow,
        arrow: &ArrowRow,
        icon: ArrowIcon,
        cx: &Context<Self>,
    ) -> TreeRow {
        if !arrow.is_draggable() {
            return row;
        }
        let (host, entry, view) = (self.library.host(), &arrow.entry, cx.entity());
        let carried = CarriedArrow::new(host, &entry.namespace, entry.name.clone(), icon);
        row.on_drag(
            carried.from_the_sidebar(),
            move |carried, grabbed_at, window, cx| {
                view.update(cx, |sidebar, _| {
                    sidebar.take_up(Carried::from(carried), window);
                });
                carried.lift(grabbed_at, window, cx)
            },
        )
    }

    pub(in crate::views::sidebar) fn carry_folder(
        &self,
        row: TreeRow,
        folder: &FolderRow,
        icon: IconName,
        cx: &Context<Self>,
    ) -> TreeRow {
        let view = cx.entity();
        let carried = CarriedFolder {
            host: self.library.host().to_owned(),
            id: folder.id.clone(),
            name: SharedString::from(folder.name.clone()),
            icon,
        };
        row.on_drag(carried, move |carried, grabbed_at, window, cx| {
            view.update(cx, |sidebar, _| {
                sidebar.take_up(Carried::from(carried), window);
            });
            carried.lift(grabbed_at, cx)
        })
    }
}
