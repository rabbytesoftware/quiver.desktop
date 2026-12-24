use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Task, Window};
use quiver_state::domain::LOCAL_CONNECTION_ID;
use quiver_ui::ArrowIcon;

use crate::model::AppModel;
use crate::views::carried_arrow::CarriedArrow;
use crate::views::sidebar::Sidebar;

pub const CARD: &str = "card-beside";
pub const PAGE: &str = "page-beside";
const SIDEBAR: f32 = 300.0;
const PLACE: f32 = 100.0;

pub struct CardBeside {
    pub app: Entity<AppModel>,
    pub sidebar: Entity<Sidebar>,
    pub arrow: &'static str,
    pub name: &'static str,
    pub asking: Option<Task<()>>,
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
            beside.asking = arrow.leave_on_page(&beside.app, window, cx);
        });
        let page = div()
            .debug_selector(|| PAGE.into())
            .size(px(PLACE))
            .on_drop(left);
        div()
            .size_full()
            .flex()
            .child(div().w(px(SIDEBAR)).h_full().child(self.sidebar.clone()))
            .child(card)
            .child(page)
    }
}
