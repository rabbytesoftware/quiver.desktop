use gpui::{transparent_black, Hsla};
use quiver_theme::Radius;

use crate::buttons::banner_role::BannerRole;
use crate::buttons::button_tone::ButtonTone;
use crate::buttons::face::Face;
use crate::buttons::icon_button::IconButton;
use crate::buttons::icon_button_shape::IconButtonShape;
use crate::style::palette::{behind, Palette};

const ART_SIDE: f32 = 30.0;
const ART_WASH: f32 = 0.34;
const ART_HOVERED_WASH: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum IconButtonLook {
    #[default]
    Header,
    Sidebar,
    Dialog,
    Corner,
    Art(Hsla),
    Small,
    Banner(BannerRole, Hsla),
}

impl IconButtonLook {
    pub(crate) fn shape(self) -> IconButtonShape {
        let [side, icon, radius, border] = match self {
            Self::Header | Self::Sidebar => [28.0, 16.0, Radius::ROW, 0.0],
            Self::Dialog => [28.0, 16.0, Radius::CONTROL, 0.0],
            Self::Corner => [24.0, 14.0, Radius::BADGE, 0.0],
            Self::Art(_) => [ART_SIDE, 16.0, ART_SIDE / 2.0, 0.0],
            Self::Small => [20.0, 12.0, Radius::BADGE, 0.0],
            Self::Banner(..) => [IconButton::BANNER_WIDTH, 18.0, Radius::CONTROL, 1.0],
        };
        IconButtonShape {
            side,
            icon,
            radius,
            border,
        }
    }

    pub(crate) fn ring(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Art(ink) | Self::Banner(_, ink) => ink,
            Self::Header | Self::Sidebar | Self::Dialog | Self::Corner | Self::Small => {
                palette.tint
            }
        }
    }

    pub(crate) fn selected(
        self,
        palette: &Palette,
    ) -> Hsla {
        match self {
            Self::Sidebar => palette.on_glass(palette.sidebar_soft_strong),
            Self::Art(ink) => behind(ink).opacity(ART_HOVERED_WASH),
            Self::Header | Self::Dialog | Self::Corner | Self::Small | Self::Banner(..) => {
                palette.soft_strong
            }
        }
    }

    pub(crate) fn faces(
        self,
        palette: &Palette,
    ) -> (Face, Face) {
        let rest = Face {
            background: transparent_black(),
            text: palette.foreground,
            line: transparent_black(),
        };
        let filled = |background| Face { background, ..rest };
        match self {
            Self::Header | Self::Small => (rest, filled(palette.soft_strong)),
            Self::Sidebar => {
                let inked = |background| Face {
                    background,
                    text: palette.sidebar_foreground,
                    ..rest
                };
                (
                    inked(transparent_black()),
                    inked(palette.on_glass(palette.sidebar_soft_strong)),
                )
            }
            Self::Dialog => (rest, rest),
            Self::Corner => (filled(palette.card), filled(palette.card)),
            Self::Art(ink) => {
                let over = |wash| Face {
                    text: ink,
                    ..filled(behind(ink).opacity(wash))
                };
                (over(ART_WASH), over(ART_HOVERED_WASH))
            }
            Self::Banner(role, ink) => {
                let look = ButtonTone::Banner(role, ink).look(palette);
                (look.rest, look.hover)
            }
        }
    }
}
