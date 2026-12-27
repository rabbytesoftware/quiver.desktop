use gpui::prelude::*;
use gpui::{div, px, Context, Window};
use quiver_ui::TileArt;

pub struct ShownCards {
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub count: usize,
    pub draws: usize,
}

impl Render for ShownCards {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        self.draws += 1;
        let (icon, banner) = (self.icon.clone(), self.banner.clone());
        let card = move |_| {
            let art = TileArt::new("Docker", "docker", "D", super::RED_HUE);
            let art = art
                .icon(icon.clone().map(Into::into))
                .banner(banner.clone().map(Into::into));
            div().relative().w(px(200.0)).h(px(100.0)).child(art)
        };
        div().size_full().children((0..self.count).map(card))
    }
}
