use gpui::{point, px, Entity, Modifiers, MouseButton, Pixels, Point, VisualTestContext};
use quiver_state::sidebar::DropMark;

use crate::views::sidebar::Sidebar;

const JUST_LIFTED: f32 = 3.0;

pub fn at(
    row: &'static str,
    along: f32,
    cx: &mut VisualTestContext,
) -> Point<Pixels> {
    let bounds = cx.debug_bounds(row).expect(row);
    point(bounds.center().x, bounds.top() + bounds.size.height * along)
}

pub fn move_to(
    to: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

pub fn carry(
    from: Point<Pixels>,
    to: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    move_to(from + point(px(JUST_LIFTED), px(0.0)), cx);
    move_to(to, cx);
}

pub fn let_go(
    to: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

pub fn mark_in(
    sidebar: &Entity<Sidebar>,
    cx: &mut VisualTestContext,
) -> Option<DropMark> {
    sidebar.update(cx, |sidebar, _| {
        let landing = sidebar.landing()?;
        let held = sidebar.drag.held.as_ref()?;
        let aimed = sidebar
            .library
            .list
            .mark_of(&held.carried.dragged, &landing);
        assert_eq!(sidebar.drag.mark, aimed, "what is drawn is where it lands");
        aimed
    })
}

pub fn is_at_rest(
    sidebar: &Entity<Sidebar>,
    cx: &mut VisualTestContext,
) -> bool {
    let is_carried = cx.update(|_, cx| cx.has_active_drag());
    sidebar.read_with(cx, |sidebar, _| {
        !is_carried && sidebar.drag.held.is_none() && sidebar.drag.mark.is_none()
    })
}
