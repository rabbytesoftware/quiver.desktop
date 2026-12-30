use gpui::prelude::*;
use gpui::{div, px, Context, Window};
use quiver_ui::{tooltip, TipExt};

#[derive(Default)]
pub(super) struct Moving {
    pub(super) is_away: bool,
    pub(super) is_covered: bool,
    pub(super) is_gone: bool,
    pub(super) frames: usize,
}

impl Render for Moving {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        self.frames += 1;
        let words = div()
            .id("words")
            .size(px(30.0))
            .child("7")
            .tip(tooltip("Seven"));
        let placed = div().absolute().top_0().left(px(match self.is_away {
            true => 200.0,
            false => 0.0,
        }));
        div()
            .size_full()
            .relative()
            .when(!self.is_gone, |page| page.child(placed.child(words)))
            .when(self.is_covered, |page| {
                page.child(div().absolute().size_full().occlude())
            })
    }
}
