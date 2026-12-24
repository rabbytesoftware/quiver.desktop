use gpui::prelude::*;
use gpui::{div, px, white, App, Div, Hsla, Pixels, Size, Window};

use crate::pictures::dot_pattern::DotPattern;
use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;
use crate::tiles::art_look::ArtLook;
use crate::tiles::art_text;
use crate::tiles::drawn_look::DrawnLook;
use crate::tiles::large::large_art;
use crate::tiles::tile_art::{TileArt, GHOST_OPACITY, GHOST_TRACKING};

#[derive(IntoElement)]
pub struct FlyingArt {
    art: TileArt,
    share: f32,
    size: Size<Pixels>,
    named: Option<Div>,
}

impl FlyingArt {
    pub fn new(
        art: TileArt,
        looks: [ArtLook; 2],
        share: f32,
        size: Size<Pixels>,
    ) -> Self {
        let [from, to] = looks.map(ArtLook::share_of_banner);
        let named = (looks[1] == ArtLook::Card).then(|| art.named());
        Self {
            share: from + (to - from) * share,
            art,
            size,
            named,
        }
    }

    fn mark(
        &self,
        look: &DrawnLook,
    ) -> Div {
        let mark = look.mark;
        let ink = self.art.letter_ink();
        let letter = art_text::letter(self.art.letter.clone(), mark.text, mark.tracking, ink);
        let drawn = div()
            .size_full()
            .rounded(px(mark.radius))
            .flex()
            .items_center()
            .justify_center()
            .bg(white().opacity(mark.opacity))
            .child(letter);
        let square = div()
            .absolute()
            .left(px(mark.left))
            .top(px(mark.top))
            .size(px(mark.side));
        match self.art.icon.clone() {
            Some(url) => square.child(
                Photo::new(url)
                    .radius(mark.radius)
                    .as_decoded()
                    .stand_in(drawn),
            ),
            None => square.child(drawn),
        }
    }

    fn drawn(
        &self,
        look: &DrawnLook,
    ) -> Div {
        let ink = white().opacity(GHOST_OPACITY);
        let letter = self.art.letter.clone();
        let ghost = art_text::letter(letter, look.ghost_text, GHOST_TRACKING, ink);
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
            .child(self.mark(look))
    }
}

impl RenderOnce for FlyingArt {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (mode, tone) = (cx.quiver().mode, cx.quiver().drawn);
        let card = self.art.look(mode, self.size);
        let banner = large_art::look(&self.art, tone, self.size);
        let drawn = self.drawn(&card.towards(banner, self.share));
        let picture = match self.art.banner {
            Some(url) => filling().child(Photo::new(url).as_decoded().stand_in(drawn)),
            None => drawn,
        };
        div()
            .debug_selector(|| "flying-art".into())
            .relative()
            .size_full()
            .child(picture)
            .children(self.named)
    }
}

fn filling() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden()
}
