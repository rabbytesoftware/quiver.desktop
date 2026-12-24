use crate::gradient::{fill, Backing, Conditions, Fill, Rgba, SpaceTheme, Strength, Texture};
use crate::painted::mode_of;
use crate::tint::Tint;

const CHANNEL_MAX: f64 = 255.0;
const OPAQUE: f64 = 1.0;

#[derive(Debug, Clone, PartialEq)]
pub struct WindowCoat {
    pub veil: Option<Rgba>,
    pub fill: Fill,
    pub texture: Texture,
}

impl WindowCoat {
    pub fn painted(
        theme: &SpaceTheme,
        conditions: Conditions,
    ) -> Self {
        Self {
            veil: conditions.veil(),
            fill: fill(theme, conditions),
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
        let channels =
            [ground.r, ground.g, ground.b].map(|channel| f64::from(channel) * CHANNEL_MAX);
        Self {
            fill: Fill::Solid(Rgba::new(channels, ground_alpha(backing))),
            ..plain
        }
    }
}

fn ground_alpha(backing: Backing) -> f64 {
    if !backing.is_see_through() {
        return OPAQUE;
    }
    Strength::of(SpaceTheme::default().opacity(), backing).window_alpha()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{Color, Oklch};
    use crate::contrast::contrast;
    use crate::painted::{color_of, conditions};
    use crate::tokens::{Mode, Tokens};

    const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
    const TEXT: f32 = 4.5;

    fn solid(coat: &WindowCoat) -> Rgba {
        coat.fill.sample([0.0; 2], [1.0; 2])
    }

    fn hues() -> impl Iterator<Item = Tint> {
        let hues = (0_u8..24).map(|step| Oklch::new(0.6, 0.15, f32::from(step) * 15.0));
        hues.map(|hue| Tint::of(hue.to_color()))
    }

    #[test]
    fn auto_paints_the_art_s_ground_as_strongly_as_a_picked_colour() {
        const CASES: [(Backing, f64); 3] = [
            (Backing::Translucent, 0.454),
            (Backing::Untinted, 0.454),
            (Backing::Opaque, 1.0),
        ];
        for (tint, mode) in hues().flat_map(|tint| MODES.map(|mode| (tint, mode))) {
            for (backing, alpha) in CASES {
                let painted = solid(&WindowCoat::tinted(tint, conditions(mode, backing)));
                let ground = tint.tokens(mode, backing).ground;
                assert!((painted.alpha() - alpha).abs() < 1e-9, "{painted:?}");
                let shown = color_of(painted).with_alpha(1.0);
                assert_eq!(shown.to_rgba8(), ground.to_rgba8(), "{mode:?} {backing:?}");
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
                veil: None,
                fill: Fill::Solid(Rgba::new([shade; 3], alpha)),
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

    fn lowest_muted(
        (tokens, coat): &(Tokens, WindowCoat),
        wash: Color,
    ) -> f32 {
        let veil = color_of(coat.veil.expect("a veil"));
        let over = |desktop: Color| {
            let seen = color_of(solid(coat)).over(veil.over(desktop));
            contrast(tokens.sidebar_muted_foreground, wash.over(seen))
        };
        over(Color::BLACK).min(over(Color::WHITE))
    }

    #[test]
    fn on_windows_muted_text_reads_and_on_a_row_s_wash_too() {
        const CLEAR: Color = Color::rgba(0.0, 0.0, 0.0, 0.0);
        const FLOORS: [(Mode, f32, f32); 2] = [(Mode::Light, 4.2, 4.0), (Mode::Dark, 4.0, 3.8)];
        for (mode, plain, washed) in FLOORS {
            for look in sidebar_looks(mode) {
                let ratios = [CLEAR, look.0.sidebar_soft].map(|wash| lowest_muted(&look, wash));
                assert!(ratios[0] >= plain, "{mode:?} {look:?}: {ratios:?}");
                assert!(ratios[1] >= washed, "{mode:?} {look:?}: {ratios:?}");
            }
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
                let veil = color_of(coat.veil.expect("a veil"));
                for desktop in [Color::BLACK, Color::WHITE] {
                    let seen = color_of(solid(&coat)).over(veil.over(desktop));
                    let ratio = contrast(tokens.sidebar_foreground, seen);
                    assert!(ratio >= TEXT, "{mode:?} {coat:?} over {desktop:?}: {ratio}");
                }
            }
        }
    }
}
