use gpui::prelude::*;
use gpui::{div, px, AnyElement, ScrollHandle, Window};
use quiver_ui::TreeRow;

pub(super) type Band = (f32, f32);

const BEYOND_THE_EDGE: f32 = 240.0;

pub(super) struct RowsInView {
    from: f32,
    to: f32,
    at: f32,
    skipped: f32,
    drawn: Vec<AnyElement>,
    always_drawn: [Option<Band>; 3],
}

impl RowsInView {
    pub(super) fn new(
        scroll: &ScrollHandle,
        always_drawn: [Option<Band>; 3],
        window: &Window,
    ) -> Self {
        let from = -f32::from(scroll.offset().y);
        let height = window
            .viewport_size()
            .height
            .max(scroll.bounds().size.height);
        Self {
            from: from - BEYOND_THE_EDGE,
            to: from + f32::from(height) + BEYOND_THE_EDGE,
            at: 0.0,
            skipped: 0.0,
            drawn: Vec::new(),
            always_drawn,
        }
    }

    pub(super) fn inside(&self) -> Self {
        Self {
            skipped: 0.0,
            drawn: Vec::new(),
            ..*self
        }
    }

    pub(super) fn add(
        &mut self,
        count: usize,
        draw: impl FnOnce() -> Vec<AnyElement>,
    ) {
        let (top, height) = (self.at, count as f32 * TreeRow::PITCH);
        self.at += height;
        let bottom = self.at;
        let is_in = |(from, to): &Band| bottom > *from && top < *to;
        let is_always_drawn = self.always_drawn.iter().flatten().any(is_in);
        let is_out_of_view = self.at < self.from || top > self.to;
        if is_out_of_view && !is_always_drawn {
            self.skipped += height;
            return;
        }
        self.leave_room();
        self.drawn.extend(draw());
    }

    pub(super) fn add_fold(
        &mut self,
        count: usize,
        fold: impl IntoElement,
    ) {
        self.at += count as f32 * TreeRow::PITCH;
        self.leave_room();
        self.drawn.push(fold.into_any_element());
    }

    pub(super) fn finish(mut self) -> Vec<AnyElement> {
        self.leave_room();
        self.drawn
    }

    fn leave_room(&mut self) {
        if self.skipped <= 0.0 {
            return;
        }
        let room = div().flex_none().h(px(self.skipped));
        self.drawn.push(room.into_any_element());
        self.skipped = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    const ROWS: usize = 1000;

    fn drawn_between(
        from: f32,
        to: f32,
        around_the_holder: Option<Band>,
    ) -> (Vec<usize>, usize) {
        let mut rows = RowsInView {
            from,
            to,
            at: 0.0,
            skipped: 0.0,
            drawn: Vec::new(),
            always_drawn: [around_the_holder, None, None],
        };
        let drawn = RefCell::new(Vec::new());
        for row in 0..ROWS {
            rows.add(1, || {
                drawn.borrow_mut().push(row);
                vec![div().into_any_element()]
            });
        }
        (drawn.into_inner(), rows.finish().len())
    }

    #[test]
    fn only_the_rows_in_view_are_drawn_and_the_others_keep_their_room() {
        let pitch = TreeRow::PITCH;
        assert_eq!(
            drawn_between(10.5 * pitch, 12.5 * pitch, None),
            (vec![10, 11, 12], 5)
        );
        assert_eq!(drawn_between(-pitch, 0.5 * pitch, None), (vec![0], 2));
    }

    #[test]
    fn the_holder_and_the_rows_beside_it_are_drawn_in_their_order() {
        let pitch = TreeRow::PITCH;
        let around = |row: f32| Some(((row - 0.5) * pitch, (row + 1.5) * pitch));
        let (from, to) = (10.5 * pitch, 11.5 * pitch);
        assert_eq!(drawn_between(from, to, around(3.0)).0, [2, 3, 4, 10, 11]);
        assert_eq!(
            drawn_between(from, to, around(50.0)).0,
            [10, 11, 49, 50, 51]
        );
    }
}
