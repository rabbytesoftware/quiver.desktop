mod carried_from;
mod carried_row;
mod in_hand;
mod in_the_air;
mod left_on_page;

use gpui::prelude::*;
use gpui::{App, Entity, Pixels, Point, SharedString, Window};
use quiver_ui::ArrowIcon;

use self::in_the_air::InTheAir;

pub use carried_from::CarriedFrom;
pub use carried_row::CarriedRow;
pub use in_hand::in_hand;
pub use left_on_page::LeftOnPage;

#[derive(Clone)]
pub struct CarriedArrow {
    pub host: String,
    pub namespace: String,
    pub came_from: CarriedFrom,
    pub name: SharedString,
    icon: ArrowIcon,
}

impl CarriedArrow {
    pub fn new(
        host: impl Into<String>,
        namespace: impl Into<String>,
        name: impl Into<SharedString>,
        icon: ArrowIcon,
    ) -> Self {
        Self {
            host: host.into(),
            namespace: namespace.into(),
            came_from: CarriedFrom::Page,
            name: name.into(),
            icon,
        }
    }

    pub fn from_the_sidebar(mut self) -> Self {
        self.came_from = CarriedFrom::Sidebar;
        self
    }

    pub fn lift(
        &self,
        grabbed_at: Point<Pixels>,
        _: &mut Window,
        cx: &mut App,
    ) -> Entity<CarriedRow> {
        let row = cx.new(|_| CarriedRow {
            arrow: self.clone(),
            grabbed_at,
        });
        cx.set_global(InTheAir(row.downgrade()));
        row
    }

    pub fn is_any_lifted(cx: &App) -> bool {
        cx.has_active_drag() && InTheAir::arrow(cx).is_some()
    }

    pub fn is_lifted(
        host: &str,
        namespace: &str,
        cx: &App,
    ) -> bool {
        if !cx.has_active_drag() {
            return false;
        }
        InTheAir::arrow(cx).is_some_and(|arrow| arrow.host == host && arrow.namespace == namespace)
    }
}
