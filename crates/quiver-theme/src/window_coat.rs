mod page_coat;
mod sidebar_glass;

use crate::color::Color;
use crate::gradient::{fill, Backing, Conditions, Fill, SpaceTheme, Strength, Texture};
use crate::painted::{mode_of, rgba_of};
use crate::tint::Tint;

pub use page_coat::PageCoat;
pub use sidebar_glass::SidebarGlass;

#[derive(Debug, Clone, PartialEq)]
pub struct WindowCoat {
    pub fill: Fill,
    pub page: Option<PageCoat>,
    pub texture: Texture,
}

impl WindowCoat {
    pub fn painted(
        theme: &SpaceTheme,
        conditions: Conditions,
    ) -> Self {
        Self {
            fill: over_the_veil(fill(theme, conditions), conditions),
            page: None,
            texture: theme.texture(),
        }
    }

    pub fn tinted(
        tint: Tint,
        conditions: Conditions,
    ) -> Self {
        let plain = Self::painted(&SpaceTheme::default(), conditions);
        if tint.is_grey() {
            return plain;
        }
        let backing = conditions.backing();
        let ground = tint.tokens(mode_of(conditions), backing).ground;
        let painted = Fill::Solid(rgba_of(ground.with_alpha(ground_alpha(backing))));
        Self {
            fill: over_the_veil(painted, conditions),
            ..plain
        }
    }

    #[must_use]
    pub fn with_the_page(
        self,
        pane: Color,
        backing: Backing,
    ) -> Self {
        let page = backing.is_see_through().then(|| PageCoat {
            fill: self.fill.clone().under(rgba_of(pane)),
            texture_opacity: self.texture.opacity() * f64::from(Color::OPAQUE - pane.a),
        });
        Self { page, ..self }
    }
}

fn over_the_veil(
    fill: Fill,
    conditions: Conditions,
) -> Fill {
    match conditions.veil() {
        Some(veil) => fill.over(veil),
        None => fill,
    }
}

fn ground_alpha(backing: Backing) -> f32 {
    if !backing.is_see_through() {
        return Color::OPAQUE;
    }
    Strength::of(SpaceTheme::default().opacity(), backing).window_alpha() as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;
    use crate::gradient::Rgba;
    use crate::mode::Mode;
    use crate::oklch::Oklch;
    use crate::painted::{color_of, conditions};
    use crate::tokens::Tokens;

    const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
    const TEXT: f32 = 4.5;

    fn solid(coat: &WindowCoat) -> Rgba {
        coat.fill.sample([0.0; 2], [1.0; 2])
    }

    fn hues() -> impl Iterator<Item = Tint> {
        let hues = (0_u8..24).map(|step| Oklch::new(0.6, 0.15, f32::from(step) * 15.0));
        hues.map(|hue| Tint::of(hue.to_color()))
    }

    fn is_same(
        shown: Color,
        wanted: Color,
    ) -> bool {
        let channels = |color: Color| [color.r, color.g, color.b, color.a];
        let mut pairs = channels(shown).into_iter().zip(channels(wanted));
        pairs.all(|(shown, wanted)| (shown - wanted).abs() < 1e-4)
    }

    #[test]
    fn auto_paints_the_art_s_ground_as_strongly_as_a_picked_colour() {
        const CASES: [(Backing, f32); 3] = [
            (Backing::Translucent, 0.454),
            (Backing::Untinted, 0.454),
            (Backing::Opaque, 1.0),
        ];
        for (tint, mode) in hues().flat_map(|tint| MODES.map(|mode| (tint, mode))) {
            for (backing, alpha) in CASES {
                let painted = solid(&WindowCoat::tinted(tint, conditions(mode, backing)));
                let ground = tint.tokens(mode, backing).ground.with_alpha(alpha);
                let veil = conditions(mode, backing).veil();
                let wanted = veil.map_or(ground, |veil| color_of(rgba_of(ground).over(veil)));
                assert!(
                    is_same(color_of(painted), wanted),
                    "{mode:?} {backing:?}: {painted:?}"
                );
            }
        }
    }

    #[test]
    fn with_no_colour_the_window_is_as_crowbar_leaves_it() {
        const CASES: [(Mode, Backing, f64, f64); 4] = [
            (Mode::Light, Backing::Translucent, 0.0, 0.0),
            (Mode::Dark, Backing::Translucent, 0.0, 0.4),
            (Mode::Light, Backing::Opaque, 233.0, 1.0),
            (Mode::Dark, Backing::Opaque, 19.0, 1.0),
        ];
        for (mode, backing, shade, alpha) in CASES {
            let look = conditions(mode, backing);
            let wanted = WindowCoat {
                fill: Fill::Solid(Rgba::new([shade; 3], alpha)),
                page: None,
                texture: Texture::default(),
            };
            assert_eq!(WindowCoat::painted(&SpaceTheme::default(), look), wanted);
            assert_eq!(WindowCoat::tinted(Tint::GREY, look), wanted);
        }
    }

    fn sidebar_looks(mode: Mode) -> impl Iterator<Item = (Tokens, WindowCoat)> {
        let look = conditions(mode, Backing::Untinted);
        let picked = (
            Tokens::neutral(mode, Backing::Untinted),
            WindowCoat::painted(&SpaceTheme::default(), look),
        );
        let tints = [Tint::GREY, Tint::UNFOCUSED].into_iter().chain(hues());
        let auto = tints.map(move |tint| {
            let tokens = tint.tokens(mode, Backing::Untinted);
            (tokens, WindowCoat::tinted(tint, look))
        });
        std::iter::once(picked).chain(auto)
    }

    fn lowest_contrast(
        coat: &WindowCoat,
        ink: Color,
        wash: Color,
    ) -> f32 {
        let over = |desktop: Color| {
            let ground = wash.over(color_of(solid(coat)).over(desktop));
            contrast(ink.over(ground), ground)
        };
        over(Color::BLACK).min(over(Color::WHITE))
    }

    fn quiet_text((tokens, coat): &(Tokens, WindowCoat)) -> [f32; 3] {
        let (ink, muted) = (tokens.sidebar_foreground, tokens.sidebar_muted_foreground);
        let resting_tab = ink.faded(Tokens::RESTING_TAB_INK);
        [
            lowest_contrast(coat, muted, Color::BLACK.faded(0.0)),
            lowest_contrast(coat, muted, ink.faded(Tokens::ROW_WASH)),
            lowest_contrast(coat, resting_tab, ink.faded(Tokens::BAR_WASH)),
        ]
    }

    #[test]
    fn on_windows_muted_text_and_a_resting_tab_read_on_what_they_stand_on() {
        const FLOORS: [(Mode, [f32; 3]); 2] = [
            (Mode::Light, [4.4, 3.9, 2.9]),
            (Mode::Dark, [4.2, 3.6, 2.8]),
        ];
        for (mode, floors) in FLOORS {
            let looks: Vec<_> = sidebar_looks(mode).map(|look| quiet_text(&look)).collect();
            let least =
                [0, 1, 2].map(|text| looks.iter().map(|look| look[text]).fold(f32::MAX, f32::min));
            let is_read = least
                .iter()
                .zip(floors)
                .all(|(least, floor)| *least >= floor);
            assert!(is_read, "{mode:?}: {least:?}, not {floors:?}");
        }
    }

    #[test]
    fn only_windows_glass_changes_muted_text() {
        for mode in MODES {
            let [clear, opaque, untinted] =
                [Backing::Translucent, Backing::Opaque, Backing::Untinted]
                    .map(|backing| Tokens::neutral(mode, backing).sidebar_muted_foreground);
            assert_eq!(clear, opaque, "{mode:?}");
            assert_ne!(clear, untinted, "{mode:?}");
        }
    }

    #[test]
    fn on_windows_the_sidebar_reads_over_a_black_and_a_white_desktop() {
        for mode in MODES {
            for (tokens, coat) in sidebar_looks(mode) {
                for desktop in [Color::BLACK, Color::WHITE] {
                    let seen = color_of(solid(&coat)).over(desktop);
                    let ratio = contrast(tokens.sidebar_foreground, seen);
                    assert!(ratio >= TEXT, "{mode:?} {coat:?} over {desktop:?}: {ratio}");
                }
            }
        }
    }
}
