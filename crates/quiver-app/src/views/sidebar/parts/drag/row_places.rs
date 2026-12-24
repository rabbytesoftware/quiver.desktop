use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, px, Bounds, Pixels, ScrollHandle};
use quiver_state::library::placement::DropTarget;
use quiver_ui::TreeRow;

use super::row_place::RowPlace;

const ROW_BORDER: f32 = 1.0;

#[derive(Clone, Default)]
pub(super) struct RowPlaces {
    rows: Rc<RefCell<Vec<RowPlace>>>,
    tail: Rc<Cell<Option<f32>>>,
    drawn_at: Rc<Cell<Option<Pixels>>>,
}

impl RowPlaces {
    pub fn forget(&self) {
        self.rows.borrow_mut().clear();
        self.tail.set(None);
        self.drawn_at.set(None);
    }

    pub fn note_row(
        &self,
        target: DropTarget,
        earliest: f32,
    ) -> impl IntoElement {
        let rows = self.rows.clone();
        let note = move |bounds: Bounds<Pixels>, shown: Bounds<Pixels>| {
            if shown.is_empty() {
                return;
            }
            rows.borrow_mut().push(RowPlace {
                target,
                earliest,
                top: bounds.top().into(),
                height: bounds.size.height.into(),
            });
        };
        canvas(
            move |bounds, window, _| note(bounds, bounds.intersect(&window.content_mask().bounds)),
            |_, (), _, _| {},
        )
        .absolute()
        .inset(px(-ROW_BORDER))
    }

    pub fn drawn_at(&self) -> Option<Pixels> {
        self.drawn_at.get()
    }

    pub fn note_tail(
        &self,
        scroll: &ScrollHandle,
    ) -> impl IntoElement {
        let (tail, drawn_at) = (self.tail.clone(), self.drawn_at.clone());
        let scroll = scroll.clone();
        canvas(
            move |bounds, _, _| {
                tail.set(Some(bounds.top().into()));
                drawn_at.set(Some(scroll.offset().y));
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full()
    }

    pub fn at(
        &self,
        y: f32,
    ) -> Option<(DropTarget, f32)> {
        if self.tail.get().is_some_and(|tail| y >= tail) {
            return Some((DropTarget::EmptySpace, 0.0));
        }
        let rows = self.rows.borrow();
        let row = rows.iter().find(|row| {
            let margin = (TreeRow::PITCH - row.height) / 2.0;
            (row.top - margin..row.top + row.height + margin).contains(&y)
        })?;
        Some((row.target.clone(), row.along(y)))
    }
}
