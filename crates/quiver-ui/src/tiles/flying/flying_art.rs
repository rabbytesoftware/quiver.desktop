use gpui::prelude::*;
use gpui::{div, px, App, Div, Hsla, Pixels, Size, Window};

use crate::motion::flights::art_look::ArtLook;
use crate::pictures::dot_pattern::DotPattern;
use crate::pictures::photo::Photo;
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

    fn look(
        &self,
        cx: &App,
    ) -> DrawnLook {
        let card = self.art.look(self.size, cx);
        let banner = large_art::look(&self.art, self.size, cx);
        card.towards(banner, self.share)
    }

    fn drawn(
        &self,
        look: &DrawnLook,
        letter_ink: Hsla,
    ) -> Div {
        let ink = Hsla::from(look.ink);
        let letter = self.art.letter.clone();
        let ghost = art_text::letter(
            letter,
            look.ghost_text,
            GHOST_TRACKING,
            ink.opacity(GHOST_OPACITY),
        );
        let icon = self
            .art
            .icon
            .clone()
            .map(|url| Photo::new(url).only_moved());
        filling()
            .bg(Hsla::from(look.ground))
            .child(DotPattern::Art.in_color(ink.opacity(look.dots)))
            .child(
                div()
                    .absolute()
                    .right(px(look.ghost_right))
                    .bottom(px(look.ghost_bottom))
                    .child(ghost),
            )
            .child(look.mark.placed((&self.art.letter, letter_ink), icon))
    }
}

impl RenderOnce for FlyingArt {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let drawn = self.drawn(&self.look(cx), self.art.letter_ink(cx));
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
    use gpui::{size, SharedString, TestAppContext};
    use quiver_theme::art::{ArtGround, Surface};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Color, Mode, Tokens};

    use super::*;
    use crate::style::palette::hsla;
    use crate::tiles::art::art_grounds::ArtGrounds;
    use crate::tiles::art::icon_reader::IconReader;
    use crate::tiles::large::large_card::LargeCard;

    const RED_HUE: f32 = 25.0;
    const LIGHT_BLUE: Color = Color::rgba(0.49, 0.78, 0.98, 1.0);

    struct BlueIcons;

    impl IconReader for BlueIcons {
        fn ground(
            &self,
            hue: f32,
            icon: Option<&SharedString>,
            _: &App,
        ) -> ArtGround {
            icon.map_or(ArtGround::OfHue(hue), |_| ArtGround::OfIcon(LIGHT_BLUE))
        }

        fn look_at(
            &self,
            _: &SharedString,
            _: &mut App,
        ) {
        }
    }

    fn art(icon: Option<&'static str>) -> TileArt {
        TileArt::new("Docker", "docker", "D", RED_HUE).icon(icon.map(Into::into))
    }

    #[gpui::test]
    fn a_card_its_banner_and_the_flight_between_them_have_the_ground_and_ink_of_the_icon(
        cx: &mut TestAppContext
    ) {
        cx.update(|cx| ArtGrounds::install(BlueIcons, cx));
        for mode in [Mode::Light, Mode::Dark] {
            let tokens = Tokens::neutral(mode, Backing::Opaque);
            cx.update(|cx| crate::install(cx, mode, Backing::Opaque, &tokens));
            let hue = ArtGround::OfHue(RED_HUE);
            for (icon, wanted) in [
                (Some("blue"), [Surface::flat(LIGHT_BLUE); 2]),
                (None, [hue.card(mode), hue.banner(mode)]),
            ] {
                let seen = [0.0, 1.0].map(|share| {
                    let looks = [ArtLook::Card, ArtLook::Banner];
                    let flying = FlyingArt::new(art(icon), looks, share, Size::default());
                    let look = cx.read(|cx| flying.look(cx));
                    [look.ground, look.ink]
                });
                let painted = wanted.map(|surface| {
                    let [ground, ink] = [surface.bottom(), surface.ink()];
                    [ground, ink].map(|color| hsla(color).into())
                });
                assert_eq!(seen, painted, "{icon:?} {mode:?}");
                let words = cx.read(|cx| LargeCard::ink(&art(icon), None, cx));
                assert_eq!(words, hsla(wanted[1].ink()), "{icon:?} {mode:?}");
            }
        }
    }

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
