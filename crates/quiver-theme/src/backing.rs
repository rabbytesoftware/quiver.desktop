use crate::color::Color;
use crate::gradient::{Backing, SpaceTheme, Tint as Solved};
use crate::painted::conditions;
use crate::tokens::{Mode, Tokens};

pub const fn window_backing() -> Backing {
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        return Backing::Translucent;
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
    match backing {
        Backing::Opaque => Color::OPAQUE,
        Backing::Translucent => solved.pane_alpha() as f32,
    }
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
    use crate::tint::Tint;

    #[test]
    fn only_linux_paints_an_opaque_window() {
        let wanted = match std::env::consts::OS {
            "macos" | "windows" => Backing::Translucent,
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
}
