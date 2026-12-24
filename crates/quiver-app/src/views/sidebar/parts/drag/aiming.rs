use gpui::{px, DragMoveEvent, Pixels, Point, Window};
use quiver_state::library::placement::{landing_at, Landing};
use quiver_state::sidebar::EdgeScroll;

use super::{Carried, Held};
use crate::views::sidebar::Sidebar;

impl Sidebar {
    pub(in crate::views::sidebar) fn press(
        &mut self,
        at: Point<Pixels>,
    ) {
        self.drag.pressed_at = at;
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
        let (target, along) = self.drag.places.at(held.at.y.into())?;
        landing_at(&carried.dragged, &target, along)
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
        let landing = self.landing();
        self.drag.mark = landing.and_then(|landing| {
            let held = self.drag.held.as_ref()?;
            self.library.list.mark_of(&held.carried.dragged, &landing)
        });
        self.drag.places.forget();
        if !self.drag.is_held() {
            return;
        }
        if std::mem::take(&mut self.drag.has_new_rows) {
            window.request_animation_frame();
        }
        self.scroll_at_the_edge(window);
    }
}
