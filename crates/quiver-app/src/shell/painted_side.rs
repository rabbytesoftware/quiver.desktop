use quiver_state::shell::SidebarSide;
use quiver_theme::gradient::SidebarSide as PaintedSide;

pub(super) fn painted(side: SidebarSide) -> PaintedSide {
    match side {
        SidebarSide::Left => PaintedSide::Left,
        SidebarSide::Right => PaintedSide::Right,
    }
}
