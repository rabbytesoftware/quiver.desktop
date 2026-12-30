use gpui::{px, DragMoveEvent, MouseDownEvent, Pixels, Point, Window};
use quiver_state::library::placement::{landing_at, Dragged, Landing};
use quiver_state::sidebar::EdgeScroll;

use super::{Carried, Held};
use crate::views::sidebar::Sidebar;

impl Sidebar {
    pub(in crate::views::sidebar) fn press(
        &mut self,
        event: &MouseDownEvent,
    ) {
        self.drag.pressed_at = event.position;
        self.drag.pressed_times = event.click_count;
    }

    pub(super) fn take_up(
        &mut self,
        carried: Carried,
        window: &Window,
    ) {
        let mut held = Held::pressed(carried, self.drag.pressed_at);
        held.move_to(window.mouse_position());
        self.drag.held = Some(held);
    }

    pub(super) fn carry<T>(
        &mut self,
        carried: &Carried,
        event: &DragMoveEvent<T>,
    ) {
        let at = event.event.position;
        let held = self
            .drag
            .held
            .take()
            .filter(|held| &held.carried == carried);
        let mut held = held.unwrap_or_else(|| Held::pressed(carried.clone(), at));
        held.move_to(at);
        self.drag.held = Some(held);
    }

    pub(super) fn is_over_the_list(
        &self,
        at: Point<Pixels>,
    ) -> bool {
        !self.library.is_still && self.library.scroll.bounds().contains(&at)
    }

    pub(super) fn landing(&self) -> Option<Landing> {
        let held = self.drag.held.as_ref().filter(|held| held.is_lifted)?;
        let carried = &held.carried;
        if carried.stays_with_its_app {
            return None;
        }
        if carried.host != self.library.host() || !self.is_over_the_list(held.at) {
            return None;
        }
        let (target, along) = self
            .drag
            .places
            .at((held.at.y - self.scrolled_since_drawn()).into())?;
        landing_at(&carried.dragged, &target, along)
    }

    fn scrolled_since_drawn(&self) -> Pixels {
        let drawn_at = self.drag.places.drawn_at();
        drawn_at.map_or(px(0.0), |drawn_at| {
            self.library.scroll.offset().y - drawn_at
        })
    }

    fn row_that_moves(&self) -> Option<Dragged> {
        let held = self.drag.held.as_ref().filter(|held| held.is_lifted)?;
        let carried = &held.carried;
        let is_moved = !carried.stays_with_its_app && carried.host == self.library.host();
        is_moved.then(|| carried.dragged.clone())
    }

    fn edge_pull(&self) -> f32 {
        let held = self.drag.held.as_ref().filter(|held| held.is_lifted);
        let Some(held) = held.filter(|_| !self.library.is_still) else {
            return 0.0;
        };
        let list = self.library.scroll.bounds();
        if !(list.left()..list.right()).contains(&held.at.x) {
            return 0.0;
        }
        let edges = EdgeScroll {
            top: list.top().into(),
            bottom: list.bottom().into(),
        };
        edges.pull(held.at.y.into())
    }

    fn scroll_at_the_edge(
        &self,
        window: &Window,
    ) {
        let scroll = &self.library.scroll;
        let (before, lowest) = (scroll.offset(), -scroll.max_offset().height);
        let mut offset = before;
        offset.y = (before.y - px(self.edge_pull())).clamp(lowest.min(px(0.0)), px(0.0));
        if offset != before {
            scroll.set_offset(offset);
            window.request_animation_frame();
        }
    }

    pub(in crate::views::sidebar) fn aim(
        &mut self,
        window: &Window,
    ) {
        let (landing, scrolled) = (self.landing(), self.scrolled_since_drawn());
        self.drag.mark = landing.and_then(|landing| {
            let held = self.drag.held.as_ref()?;
            self.library.list.mark_of(&held.carried.dragged, &landing)
        });
        self.drag.dimmed = self.row_that_moves();
        self.drag.places.forget();
        if !self.drag.is_held() {
            return;
        }
        let has_new_rows = std::mem::take(&mut self.drag.has_new_rows);
        if has_new_rows || scrolled != px(0.0) {
            window.request_animation_frame();
        }
        self.scroll_at_the_edge(window);
    }
}
