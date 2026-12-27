use gpui::prelude::*;
use gpui::{div, px, relative, App, Corners, Div, Pixels, Size, Window};
use quiver_theme::art::Surface;

use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::hsla;
use crate::tiles::art::art_text;
use crate::tiles::art::drawn_look::DrawnLook;
use crate::tiles::art::drawn_mark::DrawnMark;
use crate::tiles::art::filling::filling;
use crate::tiles::tile_art::{TileArt, GHOST_OPACITY, GHOST_TRACKING};

const GHOST_TEXT: f32 = 320.0;
const GHOST_RIGHT: f32 = 20.0;
const GHOST_BOTTOM: f32 = -60.0;
const MARK: DrawnMark = DrawnMark {
    left: 0.0,
    top: 0.0,
    side: 132.0,
    radius: 0.0,
    text: 76.0,
    tracking: -0.04,
    opacity: 0.95,
};
const MIDDLE: f32 = 0.5;

pub(super) fn surface(
    art: &TileArt,
    measured: Option<Surface>,
    cx: &App,
) -> Surface {
    measured.unwrap_or_else(|| art.ground(cx).banner(cx.quiver().mode))
}

pub(crate) fn look(
    art: &TileArt,
    size: Size<Pixels>,
    cx: &App,
) -> DrawnLook {
    let ground = surface(art, None, cx);
    let beside = |side: Pixels| (f32::from(side) - MARK.side) * MIDDLE;
    DrawnLook {
        ground: hsla(ground.bottom()).into(),
        ink: hsla(ground.ink()).into(),
        dots: 0.0,
        ghost_text: GHOST_TEXT,
        ghost_right: GHOST_RIGHT,
        ghost_bottom: GHOST_BOTTOM,
        mark: DrawnMark {
            left: beside(size.width),
            top: beside(size.height),
            ..MARK
        },
    }
}

#[derive(IntoElement)]
pub(crate) struct LargeArt {
    pub art: TileArt,
    pub corners: Corners<Pixels>,
}

impl LargeArt {
    fn drawn(
        &self,
        cx: &App,
    ) -> Div {
        let (ground, letter_ink) = (surface(&self.art, None, cx), self.art.letter_ink(cx));
        let ink = hsla(ground.ink()).opacity(GHOST_OPACITY);
        let ghost = art_text::letter(self.art.letter.clone(), GHOST_TEXT, GHOST_TRACKING, ink);
        let icon = self.art.icon.clone().map(Photo::new);
        let mark = MARK.square((&self.art.letter, letter_ink), icon);
        let half = px(-MARK.side * MIDDLE);
        filling()
            .debug_selector(|| "large-art-drawn".into())
            .rounded_tl(self.corners.top_left)
            .rounded_tr(self.corners.top_right)
            .rounded_br(self.corners.bottom_right)
            .rounded_bl(self.corners.bottom_left)
            .bg(hsla(ground.bottom()))
            .child(
                div()
                    .absolute()
                    .right(px(GHOST_RIGHT))
                    .bottom(px(GHOST_BOTTOM))
                    .child(ghost),
            )
            .child(
                mark.left(relative(MIDDLE))
                    .top(relative(MIDDLE))
                    .ml(half)
                    .mt(half),
            )
    }
}

impl RenderOnce for LargeArt {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let is_drawn = self.art.is_drawn(cx);
        if is_drawn {
            self.art.look_at_icon(cx);
        }
        let drawn = is_drawn.then(|| self.drawn(cx));
        let banner = self.art.banner_photo();
        let banner = banner.map(|banner| banner.corners(self.corners));
        match (banner, drawn) {
            (Some(banner), Some(drawn)) => filling().child(banner.stand_in(drawn)),
            (banner, drawn) => filling().children(banner).children(drawn),
        }
    }
}
