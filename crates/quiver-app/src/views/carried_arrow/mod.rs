mod carried_row;
mod in_the_air;

use gpui::prelude::*;
use gpui::{App, Entity, Pixels, Point, SharedString, Window};
use quiver_ui::ArrowIcon;

use self::in_the_air::InTheAir;

pub use carried_row::CarriedRow;

#[derive(Clone)]
pub struct CarriedArrow {
    pub host: String,
    pub namespace: String,
    name: SharedString,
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
            name: name.into(),
            icon,
        }
    }

    pub fn lift(
        &self,
        _: Point<Pixels>,
        _: &mut Window,
        cx: &mut App,
    ) -> Entity<CarriedRow> {
        let row = cx.new(|_| CarriedRow(self.clone()));
        cx.set_global(InTheAir(row.downgrade()));
        row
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
