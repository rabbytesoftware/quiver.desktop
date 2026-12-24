use crate::color::Color;
use crate::gradient::{Backing, SpaceTheme, Tint as Solved};
use crate::painted::conditions;
use crate::tokens::{Mode, Tokens};

pub const fn window_backing() -> Backing {
    if cfg!(target_os = "macos") {
        return Backing::Translucent;
    }
    if cfg!(target_os = "windows") {
        return Backing::Untinted;
    }
    Backing::Opaque
}

pub(crate) fn resting_pane_alpha(
    mode: Mode,
    backing: Backing,
) -> f32 {
    let solved = Solved::of(&SpaceTheme::default(), conditions(mode, backing));
    pane_alpha(solved, backing)
}

pub(crate) fn pane_alpha(
    solved: Solved,
    backing: Backing,
) -> f32 {
    if backing.is_see_through() {
        return solved.pane_alpha() as f32;
    }
    Color::OPAQUE
}

impl Tokens {
    pub(crate) fn with_pane_alpha(
        self,
        mode: Mode,
        alpha: f32,
    ) -> Self {
        let pane = self.solid.with_alpha(alpha);
        let sidebar_selected = match mode {
            Mode::Light => self.solid,
            Mode::Dark => pane,
        };
        Self {
            pane,
            sidebar_selected,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Oklch;
    use crate::contrast::contrast;
    use crate::gradient::fill;
    use crate::painted::color_of;
    use crate::tint::Tint;

    #[test]
    fn each_system_backs_the_window_in_its_own_way() {
        let wanted = match std::env::consts::OS {
            "macos" => Backing::Translucent,
            "windows" => Backing::Untinted,
            _ => Backing::Opaque,
        };
        assert_eq!(window_backing(), wanted);
    }

    #[test]
    fn a_see_through_page_is_as_clear_as_crowbar_s_in_every_look() {
        const CASES: [(Mode, Backing, f32); 4] = [
            (Mode::Light, Backing::Translucent, 0.7488),
            (Mode::Dark, Backing::Translucent, 0.6984),
            (Mode::Light, Backing::Opaque, 1.0),
            (Mode::Dark, Backing::Opaque, 1.0),
        ];
        for (mode, backing, alpha) in CASES {
            for tokens in [
                Tokens::neutral(mode, backing),
                Tint::UNFOCUSED.tokens(mode, backing),
            ] {
                let pane = tokens.pane;
                assert!(
                    (pane.a - alpha).abs() < 1e-4,
                    "{mode:?} {backing:?}: {pane:?}"
                );
                assert_eq!(tokens.solid, pane.with_alpha(1.0), "{mode:?} {backing:?}");
            }
        }
    }

    #[test]
    fn the_selected_row_lets_the_window_through_only_in_the_dark() {
        let [light, dark] =
            [Mode::Light, Mode::Dark].map(|mode| Tokens::neutral(mode, Backing::Translucent));
        assert_eq!(light.sidebar_selected, light.solid);
        assert_eq!(dark.sidebar_selected, dark.pane);
    }

    const TEXT: f32 = 4.5;

    fn default_looks(mode: Mode) -> impl Iterator<Item = Tokens> {
        let hues = (0_u8..24).map(|step| Oklch::new(0.6, 0.15, f32::from(step) * 15.0));
        let tints = hues.map(|hue| Tint::of(hue.to_color()));
        let looks = [Tint::GREY, Tint::UNFOCUSED].into_iter().chain(tints);
        looks.map(move |tint| tint.tokens(mode, Backing::Untinted))
    }

    #[test]
    fn the_veil_keeps_the_sidebar_readable_over_a_black_and_a_white_desktop() {
        for mode in [Mode::Light, Mode::Dark] {
            let conditions = conditions(mode, Backing::Untinted);
            let blank = fill(&SpaceTheme::default(), conditions).sample([0.0; 2], [1.0; 2]);
            for ground in conditions.grounds() {
                let seen = color_of(blank).over(Color::from_bytes(ground.channels()));
                for look in default_looks(mode) {
                    let ratio = contrast(look.sidebar_foreground, seen);
                    assert!(ratio >= TEXT, "{mode:?} over {ground:?}: {ratio}");
                }
            }
        }
    }

    #[test]
    fn only_glass_the_system_leaves_untinted_gets_a_veil() {
        for backing in [Backing::Translucent, Backing::Opaque] {
            for mode in [Mode::Light, Mode::Dark] {
                assert_eq!(conditions(mode, backing).veil(), None, "{backing:?}");
            }
        }
    }
}
