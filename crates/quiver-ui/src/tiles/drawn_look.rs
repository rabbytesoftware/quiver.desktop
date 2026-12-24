use gpui::Rgba;

use crate::tiles::drawn_mark::DrawnMark;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DrawnLook {
    pub ground: Rgba,
    pub dots: f32,
    pub ghost_text: f32,
    pub ghost_right: f32,
    pub ghost_bottom: f32,
    pub mark: DrawnMark,
}

fn between(
    from: f32,
    to: f32,
    share: f32,
) -> f32 {
    from + (to - from) * share
}

impl DrawnMark {
    fn towards(
        self,
        other: Self,
        share: f32,
    ) -> Self {
        Self {
            left: between(self.left, other.left, share),
            top: between(self.top, other.top, share),
            side: between(self.side, other.side, share),
            radius: between(self.radius, other.radius, share),
            text: between(self.text, other.text, share).round(),
            tracking: between(self.tracking, other.tracking, share),
            opacity: between(self.opacity, other.opacity, share),
        }
    }
}

impl DrawnLook {
    pub fn towards(
        self,
        other: Self,
        share: f32,
    ) -> Self {
        let (from, to) = (self.ground, other.ground);
        Self {
            ground: Rgba {
                r: between(from.r, to.r, share),
                g: between(from.g, to.g, share),
                b: between(from.b, to.b, share),
                a: between(from.a, to.a, share),
            },
            dots: between(self.dots, other.dots, share),
            ghost_text: between(self.ghost_text, other.ghost_text, share).round(),
            ghost_right: between(self.ghost_right, other.ghost_right, share),
            ghost_bottom: between(self.ghost_bottom, other.ghost_bottom, share),
            mark: self.mark.towards(other.mark, share),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: DrawnLook = DrawnLook {
        ground: Rgba {
            r: 0.0,
            g: 0.5,
            b: 1.0,
            a: 1.0,
        },
        dots: 0.5,
        ghost_text: 100.0,
        ghost_right: -4.0,
        ghost_bottom: -20.0,
        mark: DrawnMark {
            left: 10.0,
            top: 10.0,
            side: 20.0,
            radius: 6.0,
            text: 10.0,
            tracking: 0.0,
            opacity: 1.0,
        },
    };

    #[test]
    fn a_look_begins_as_one_and_ends_as_the_other() {
        let banner = DrawnLook {
            dots: 0.0,
            ghost_text: 301.0,
            mark: DrawnMark {
                left: 210.0,
                side: 120.0,
                ..CARD.mark
            },
            ..CARD
        };
        assert_eq!(CARD.towards(banner, 0.0), CARD);
        assert_eq!(CARD.towards(banner, 1.0), banner);
        let halfway = DrawnLook {
            dots: 0.25,
            ghost_text: 201.0,
            mark: DrawnMark {
                left: 110.0,
                side: 70.0,
                ..CARD.mark
            },
            ..CARD
        };
        assert_eq!(CARD.towards(banner, 0.5), halfway);
    }
}
