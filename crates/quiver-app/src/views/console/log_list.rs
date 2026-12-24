use std::cell::Cell;
use std::rc::Rc;

use gpui::{point, px, ListAlignment, ListOffset, ListState, Pixels, Point};
use quiver_state::console::{ConsoleState, RowsChange, ShownRows};

use super::place::Place;

const DRAWN_AHEAD: f32 = 300.0;
const CLOSE_ENOUGH: f32 = 1.0;

pub(super) struct LogList {
    list: ListState,
    shown: ShownRows,
    tail: u64,
    place: Place,
    was_scrolled: Rc<Cell<bool>>,
}

impl LogList {
    pub(super) fn new() -> Self {
        let list = ListState::new(0, ListAlignment::Top, px(DRAWN_AHEAD));
        let was_scrolled = Rc::<Cell<bool>>::default();
        let scrolled = was_scrolled.clone();
        list.set_scroll_handler(move |_, _, _| scrolled.set(true));
        Self {
            list,
            shown: ShownRows::default(),
            tail: 0,
            place: Place::AtNewest,
            was_scrolled,
        }
    }

    pub(super) fn state(&self) -> ListState {
        self.list.clone()
    }

    pub(super) fn follow(
        &mut self,
        console: &ConsoleState,
        kept_head: Option<(u64, Pixels)>,
    ) {
        if kept_head.is_some() {
            self.keep_place();
        }
        self.place = self.place_now();
        if console.tail != self.tail {
            self.tail = console.tail;
            self.place = Place::AtNewest;
        }
        match (self.shown.follow(console), kept_head) {
            (Some(RowsChange::Anew { count }), Some(head)) => {
                self.list.reset(count);
                self.begin_with(head, console);
            }
            (Some(change), _) => self.take(change),
            (None, _) => {}
        }
        if self.place == Place::AtNewest {
            self.list.scroll_to(ListOffset {
                item_ix: self.list.item_count(),
                offset_in_item: px(0.0),
            });
        }
    }

    pub(super) fn keep_place(&mut self) {
        self.place = Place::Settling;
    }

    pub(super) fn past_the_edge(
        &self,
        at: Pixels,
    ) -> Option<Pixels> {
        let view = self.list.viewport_bounds();
        let nearest = at.clamp(view.top(), view.bottom());
        (at != nearest).then_some(at - nearest)
    }

    pub(super) fn inside(
        &self,
        at: Point<Pixels>,
    ) -> Point<Pixels> {
        let view = self.list.viewport_bounds();
        let foot = (view.bottom() - px(CLOSE_ENOUGH)).max(view.top());
        point(at.x, at.y.clamp(view.top(), foot))
    }

    pub(super) fn move_by(
        &mut self,
        distance: Pixels,
    ) {
        self.list.scroll_by(distance);
        self.keep_place();
    }

    pub(super) fn below_the_head(
        &self,
        index: usize,
    ) -> Option<Pixels> {
        let row = self.list.bounds_for_item(index)?;
        Some(row.top() - self.list.viewport_bounds().top())
    }

    pub(super) fn begin_at(
        &self,
        index: usize,
    ) {
        self.begin_within(index, px(0.0));
    }

    pub(super) fn begin_within(
        &self,
        index: usize,
        by: Pixels,
    ) {
        self.list.scroll_to(ListOffset {
            item_ix: index,
            offset_in_item: by,
        });
    }

    fn begin_with(
        &self,
        (line, top): (u64, Pixels),
        console: &ConsoleState,
    ) {
        let index = console.entries.partition_point(|entry| entry.id < line);
        let is_still_there = console.index_of(line).is_some();
        let above = self.list.viewport_bounds().top() - top;
        self.begin_within(
            index,
            match is_still_there {
                true => above.max(px(0.0)),
                false => px(0.0),
            },
        );
    }

    pub(super) fn head(
        &self,
        console: &ConsoleState,
    ) -> Option<(u64, Pixels)> {
        let head = self.list.logical_scroll_top();
        let entry = console.entries.get(head.item_ix)?;
        Some((entry.id, head.offset_in_item))
    }

    pub(super) fn put(
        &mut self,
        index: usize,
        wanted: impl Fn(Pixels) -> Pixels,
    ) {
        let (Some(row), Some(stands)) =
            (self.list.bounds_for_item(index), self.below_the_head(index))
        else {
            return;
        };
        let room_below = self.list.viewport_bounds().size.height - row.size.height;
        self.move_by(stands - wanted(room_below));
    }

    pub(super) fn measure_again(
        &self,
        index: usize,
    ) {
        self.list.splice(index..index + 1, 1);
    }

    fn take(
        &mut self,
        change: RowsChange,
    ) {
        match change {
            RowsChange::Anew { count } => {
                self.list.reset(count);
                self.place = Place::AtNewest;
            }
            RowsChange::Moved { dropped, added } => {
                self.list.splice(0..dropped, 0);
                let end = self.list.item_count();
                self.list.splice(end..end, added);
            }
        }
    }

    fn place_now(&self) -> Place {
        let was_scrolled = self.was_scrolled.take();
        match self.place {
            Place::Settling => Place::WhereItWasLeft,
            Place::AtNewest if !was_scrolled => Place::AtNewest,
            _ if self.is_at_newest() => Place::AtNewest,
            _ => Place::WhereItWasLeft,
        }
    }

    fn is_at_newest(&self) -> bool {
        let Some(newest) = self.list.item_count().checked_sub(1) else {
            return true;
        };
        let foot = self.list.viewport_bounds().bottom() + px(CLOSE_ENOUGH);
        self.list
            .bounds_for_item(newest)
            .is_some_and(|newest| newest.bottom() <= foot)
    }
}
