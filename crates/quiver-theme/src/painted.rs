use crate::backing::pane_alpha;
use crate::color::Color;
use crate::gradient::{Backing, Conditions, Rgb, Rgba, Scheme, SpaceTheme, Tint as Solved};
use crate::tokens::{Mode, Tokens};

const CHANNEL_MAX: f64 = 255.0;
const DEEP_SHARE: f32 = 0.14;
const MARK_SHARE: f32 = 0.4;
const DROP_LINE_SHARE: f32 = 0.45;

pub fn conditions(
    mode: Mode,
    backing: Backing,
) -> Conditions {
    let scheme = match mode {
        Mode::Light => Scheme::Light,
        Mode::Dark => Scheme::Dark,
    };
    Conditions::new(scheme, backing)
}

pub fn is_painted(theme: &SpaceTheme) -> bool {
    theme.color_count() > 0 || theme.texture().opacity() > 0.0
}

pub fn painted_tokens(
    theme: &SpaceTheme,
    conditions: Conditions,
) -> Tokens {
    let mode = match conditions.scheme() {
        Scheme::Light => Mode::Light,
        Scheme::Dark => Mode::Dark,
    };
    let neutral = Tokens::neutral(mode, conditions.backing());
    let solved = Solved::of(theme, conditions);
    let seen = neutral.with_pane_alpha(mode, pane_alpha(solved, conditions.backing()));
    let Some((ink, muted)) = solved.ink().zip(solved.muted()) else {
        return seen;
    };
    let grounded = Tokens {
        ground: opaque(solved.solid()),
        ..seen
    };
    let inked = with_ink(grounded, mode, [ink, muted].map(color_of));
    with_accent(inked, mode, opaque(solved.accent()))
}

fn with_ink(
    tokens: Tokens,
    mode: Mode,
    [ink, muted]: [Color; 2],
) -> Tokens {
    let inked = Tokens {
        sidebar_foreground: ink,
        sidebar_muted_foreground: muted,
        sidebar_line: ink.with_alpha(0.14),
        sidebar_soft: ink.with_alpha(0.08),
        sidebar_soft_strong: ink.with_alpha(0.13),
        ..tokens
    };
    match mode {
        Mode::Light => inked,
        Mode::Dark => Tokens {
            sidebar_tab: ink.with_alpha(0.17),
            sidebar_tab_foreground: ink,
            ..inked
        },
    }
}

fn with_accent(
    tokens: Tokens,
    mode: Mode,
    accent: Color,
) -> Tokens {
    let mark = match mode {
        Mode::Light => accent,
        Mode::Dark => Color::WHITE.with_alpha(MARK_SHARE).over(accent),
    };
    let ink = tokens.sidebar_foreground.with_alpha(DROP_LINE_SHARE);
    Tokens {
        tint: accent,
        tint_foreground: Color::WHITE,
        block: accent,
        block_deep: Color::BLACK.with_alpha(DEEP_SHARE).over(accent),
        drop_line: ink.over(mark),
        ..tokens
    }
}

fn opaque(color: Rgb) -> Color {
    Color::from_bytes(color.channels())
}

fn color_of(color: Rgba) -> Color {
    let [r, g, b] = color
        .channels()
        .map(|channel| (channel / CHANNEL_MAX) as f32);
    Color::rgba(r, g, b, color.alpha() as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;
    use crate::gradient::{fill, pages, Preset, SidebarSide};

    const MODES: [Mode; 2] = [Mode::Light, Mode::Dark];
    const STRENGTHS: [f64; 3] = [0.25, 0.55, 0.8];
    const WINDOW: [f64; 2] = [1440.0, 900.0];
    const PAGE_TEXT: f32 = 4.5;
    const PAGE_MUTED: f32 = 3.0;

    fn worn(
        preset: &Preset,
        strength: f64,
    ) -> SpaceTheme {
        let mut theme = SpaceTheme::default();
        theme.field_mut().apply(preset);
        theme.set_opacity(strength);
        theme
    }

    fn cases() -> impl Iterator<Item = (SpaceTheme, Mode)> {
        let presets = pages().iter().flatten();
        let themes = presets.flat_map(|preset| STRENGTHS.map(|strength| worn(preset, strength)));
        themes.flat_map(|theme| MODES.map(|mode| (theme.clone(), mode)))
    }

    fn painted_at(
        theme: &SpaceTheme,
        mode: Mode,
        at: [f64; 2],
    ) -> Color {
        color_of(fill(theme, conditions(mode, Backing::Opaque)).sample(at, WINDOW)).with_alpha(1.0)
    }

    #[test]
    fn page_text_reads_on_the_page_over_every_preset() {
        for (theme, mode) in cases() {
            let tokens = painted_tokens(&theme, conditions(mode, Backing::Opaque));
            for at in [[400.0, 60.0], [900.0, 450.0], [1400.0, 880.0]] {
                let page = tokens.pane.over(painted_at(&theme, mode, at));
                let text = contrast(tokens.foreground, page);
                let muted = contrast(tokens.muted_foreground, page);
                assert!(text >= PAGE_TEXT, "{theme:?} {mode:?}: {text}");
                assert!(muted >= PAGE_MUTED, "{theme:?} {mode:?}: {muted}");
            }
        }
    }

    #[test]
    fn white_reads_on_the_accent_of_every_preset() {
        for (theme, mode) in cases() {
            let tokens = painted_tokens(&theme, conditions(mode, Backing::Opaque));
            let ratio = contrast(tokens.tint_foreground, tokens.tint);
            assert!(ratio >= PAGE_TEXT - 0.01, "{theme:?}: {ratio}");
        }
    }

    #[test]
    fn a_selected_row_reads_on_its_own_pill() {
        for (theme, mode) in cases() {
            let tokens = painted_tokens(&theme, conditions(mode, Backing::Opaque));
            let row = tokens.sidebar_selected.over(tokens.ground);
            let ratio = contrast(tokens.sidebar_selected_foreground, row);
            assert!(ratio >= PAGE_TEXT, "{theme:?} {mode:?}: {ratio}");
        }
    }

    #[test]
    fn a_theme_with_nothing_picked_is_the_neutral_look() {
        for mode in MODES {
            let blank = painted_tokens(&SpaceTheme::default(), conditions(mode, Backing::Opaque));
            assert_eq!(blank, Tokens::neutral(mode, Backing::Opaque));
        }
    }

    #[test]
    fn only_a_see_through_window_lets_a_strong_theme_thin_the_page() {
        let theme = worn(&pages()[0][0], 0.8);
        for (backing, alpha) in [(Backing::Opaque, 1.0), (Backing::Translucent, 0.9)] {
            let pane = painted_tokens(&theme, conditions(Mode::Light, backing)).pane;
            assert!((pane.a - alpha).abs() < 1e-4, "{backing:?}: {pane:?}");
        }
    }

    #[test]
    fn texture_alone_lets_the_window_through_and_keeps_the_neutral_ink() {
        let mut theme = SpaceTheme::default();
        theme.texture_mut().turn_to(1.0, 0.0);
        let tokens = painted_tokens(&theme, conditions(Mode::Light, Backing::Translucent));
        let neutral = Tokens::neutral(Mode::Light, Backing::Translucent);
        assert!(tokens.pane.a < 1.0, "{tokens:?}");
        assert_eq!(tokens.sidebar_foreground, neutral.sidebar_foreground);
        assert_eq!(tokens.tint, neutral.tint);
    }

    #[test]
    fn the_sidebar_is_written_for_the_edge_it_stands_on() {
        let preset = pages()
            .iter()
            .flatten()
            .find(|preset| preset.swatch().len() == 3);
        let theme = worn(preset.expect("a triple"), 0.8);
        let [left, right] = [SidebarSide::Left, SidebarSide::Right].map(|side| {
            painted_tokens(
                &theme,
                conditions(Mode::Light, Backing::Opaque).with_sidebar(side),
            )
        });
        assert_ne!(left.ground, right.ground);
    }
}
