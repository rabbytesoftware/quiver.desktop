use gpui::prelude::*;
use gpui::{App, Context, Entity, Global, Pixels, Point, SharedString, WeakEntity, Window};
use quiver_state::tile::{TileInput, TileKind};
use quiver_ui::{ArrowIcon, RowLook, TreeRow};

const ROW: &str = "carried-arrow";

#[derive(Clone)]
pub struct CarriedArrow {
    pub host: String,
    pub namespace: String,
    name: SharedString,
    icon: ArrowIcon,
}

pub struct CarriedRow(CarriedArrow);

struct InTheAir(WeakEntity<CarriedRow>);

impl Global for InTheAir {}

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

    pub fn of_card(
        host: &str,
        card: &TileInput,
        icon: ArrowIcon,
    ) -> Option<Self> {
        let can_be_carried = card.kind == TileKind::Arrow && card.marks.extends.is_none();
        can_be_carried.then(|| Self::new(host, &card.namespace, card.name.clone(), icon))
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
        let row = cx.try_global::<InTheAir>().and_then(|row| row.0.upgrade());
        cx.has_active_drag()
            && row.is_some_and(|row| {
                let CarriedRow(arrow) = row.read(cx);
                arrow.host == host && arrow.namespace == namespace
            })
    }
}

impl Render for CarriedRow {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        TreeRow::new(ROW, self.0.icon.clone(), self.0.name.clone()).look(RowLook::Carried)
    }
}
