use gpui::prelude::*;
use gpui::{div, px, white, App, Div, Hsla, Pixels, Size, Window};

use crate::motion::flights::art_look::ArtLook;
use crate::pictures::dot_pattern::DotPattern;
use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;
use crate::tiles::art::art_text;
use crate::tiles::art::drawn_look::DrawnLook;
use crate::tiles::art::filling::filling;
use crate::tiles::large::large_art;
use crate::tiles::tile_art::{TileArt, GHOST_OPACITY, GHOST_TRACKING};

#[derive(IntoElement)]
pub(crate) struct FlyingArt {
    art: TileArt,
    share: f32,
    size: Size<Pixels>,
    is_named: bool,
}

impl FlyingArt {
    pub fn new(
        art: TileArt,
        looks: [ArtLook; 2],
        share: f32,
        size: Size<Pixels>,
    ) -> Self {
        let [from, to] = looks.map(ArtLook::share_of_banner);
        Self {
            share: from + (to - from) * share,
            art: art.fitting(f32::from(size.width)),
            size,
            is_named: looks[1] == ArtLook::Card,
        }
    }

    fn drawn(
        &self,
        look: &DrawnLook,
    ) -> Div {
        let ink = white().opacity(GHOST_OPACITY);
        let letter = self.art.letter.clone();
        let ghost = art_text::letter(letter, look.ghost_text, GHOST_TRACKING, ink);
        let icon = self
            .art
            .icon
            .clone()
            .map(|url| Photo::new(url).only_moved());
        filling()
            .bg(Hsla::from(look.ground))
            .child(DotPattern::Art.in_color(white().opacity(look.dots)))
            .child(
                div()
                    .absolute()
                    .right(px(look.ghost_right))
                    .bottom(px(look.ghost_bottom))
                    .child(ghost),
            )
            .child(look.mark.placed(&self.art, icon))
    }
}

impl RenderOnce for FlyingArt {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (mode, tone) = (cx.quiver().mode, cx.quiver().drawn);
        let card = self.art.look(mode, self.size);
        let banner = large_art::look(&self.art, tone, self.size);
        let drawn = self.drawn(&card.towards(banner, self.share));
        let picture = match self.art.banner_photo() {
            Some(banner) => filling().child(banner.only_moved().stand_in(drawn)),
            None => drawn,
        };
        let named = self.is_named.then(|| self.art.named(window, cx)).flatten();
        div()
            .debug_selector(|| "flying-art".into())
            .relative()
            .size_full()
            .child(picture)
            .children(named)
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn only_a_picture_on_its_way_to_a_card_has_the_name() {
        for (looks, is_named) in [
            ([ArtLook::Card, ArtLook::Banner], false),
            ([ArtLook::Banner, ArtLook::Card], true),
            ([ArtLook::Banner, ArtLook::Banner], false),
        ] {
            let art = TileArt::new("PostgreSQL", "rabbyte", "P", 255.0);
            let flying = FlyingArt::new(art, looks, 0.5, size(px(400.0), px(200.0)));
            assert_eq!(flying.is_named, is_named, "{looks:?}");
        }
    }

    #[test]
    fn a_picture_begins_and_ends_with_the_looks_of_its_places() {
        let share = |looks, share| {
            let art = TileArt::new("PostgreSQL", "rabbyte", "P", 255.0);
            FlyingArt::new(art, looks, share, Size::default()).share
        };
        let outward = [ArtLook::Card, ArtLook::Banner];
        let back = [ArtLook::Banner, ArtLook::Card];
        let large = [ArtLook::Banner; 2];
        assert_eq!(
            [0.0, 0.25, 1.0].map(|at| share(outward, at)),
            [0.0, 0.25, 1.0]
        );
        assert_eq!([0.0, 0.25, 1.0].map(|at| share(back, at)), [1.0, 0.75, 0.0]);
        assert_eq!([0.0, 0.25, 1.0].map(|at| share(large, at)), [1.0; 3]);
    }
}
