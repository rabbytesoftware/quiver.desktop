use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Window};
use quiver_state::domain::LOCAL_CONNECTION_ID;
use quiver_ui::ArrowIcon;

use crate::views::carried_arrow::CarriedArrow;
use crate::views::sidebar::Sidebar;

pub const CARD: &str = "card-beside";
pub const PAGE: &str = "page-beside";
const SIDEBAR: f32 = 300.0;
const PLACE: f32 = 100.0;

pub struct CardBeside {
    pub sidebar: Entity<Sidebar>,
    pub arrow: &'static str,
    pub name: &'static str,
}

impl Render for CardBeside {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let icon = ArrowIcon::new("G", 0.0);
        let carried = CarriedArrow::new(LOCAL_CONNECTION_ID, self.arrow, self.name, icon);
        let card = div()
            .id(CARD)
            .debug_selector(|| CARD.into())
            .size(px(PLACE))
            .on_drag(carried, CarriedArrow::lift);
        let left = cx.listener(|beside, arrow: &CarriedArrow, window, cx| {
            beside.sidebar.update(cx, |sidebar, cx| {
                sidebar.leave_on_page(arrow, window, cx);
            });
        });
        let page = div()
            .debug_selector(|| PAGE.into())
            .w(px(PLACE))
            .h_full()
            .on_drop(left);
        div()
            .size_full()
            .flex()
            .child(div().w(px(SIDEBAR)).h_full().child(self.sidebar.clone()))
            .child(page)
            .child(card)
    }
}
