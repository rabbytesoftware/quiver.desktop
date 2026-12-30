use gpui::Hsla;

use crate::pictures::icon_name::IconName;
use crate::style::palette::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
}

impl ToastKind {
    pub(super) fn sign(
        self,
        palette: &Palette,
    ) -> (IconName, Hsla) {
        match self {
            Self::Success => (IconName::Check, palette.foreground),
            Self::Error => (IconName::WarningCircle, palette.destructive),
        }
    }
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    #[test]
    fn a_failure_has_its_own_sign_and_colour() {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        let palette = Palette::of(&tokens);
        let signs = [ToastKind::Success, ToastKind::Error].map(|kind| kind.sign(&palette));
        let expected = [
            (IconName::Check, palette.foreground),
            (IconName::WarningCircle, palette.destructive),
        ];
        assert_eq!(signs, expected);
    }
}
