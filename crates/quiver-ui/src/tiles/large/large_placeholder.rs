use gpui::prelude::*;
use gpui::{div, px, App, Window};

use crate::style::active_quiver::ActiveQuiver;
use crate::tiles::large::large_card_fit::LargeCardFit;

#[derive(IntoElement)]
pub struct LargePlaceholder(LargeCardFit);

impl LargePlaceholder {
    pub fn new(fit: LargeCardFit) -> Self {
        Self(fit)
    }
}

impl RenderOnce for LargePlaceholder {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (fit, soft) = (self.0, cx.quiver().palette.soft_strong);
        let banner = div()
            .flex_none()
            .w(px(fit.banner_width))
            .h(px(fit.banner_height()))
            .bg(soft);
        let words = div().flex_1().h(px(fit.words_height()));
        let card = div().flex().w_full().bg(soft);
        match fit.is_stacked {
            true => card.flex_col().child(banner).child(words.flex_none()),
            false => card.items_center().child(words).child(banner),
        }
    }
}
