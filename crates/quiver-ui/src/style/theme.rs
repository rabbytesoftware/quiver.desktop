use gpui::{px, AnyView, App, AppContext, Entity, Global, Hsla, Window};
use gpui_component::theme::{Theme, ThemeColor, ThemeMode};
use gpui_component::Root;
use quiver_theme::{FontFamily, Mode, Radius, Tokens};

use crate::style::palette::Palette;

const SELECTION_OPACITY: f32 = 0.3;
const SCROLLBAR_OPACITY: f32 = 0.2;
const SCROLLBAR_HOVER_OPACITY: f32 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuiverTheme {
    pub mode: Mode,
    pub palette: Palette,
}

impl Global for QuiverTheme {}

impl QuiverTheme {
    pub fn new(
        mode: Mode,
        tokens: &Tokens,
    ) -> Self {
        Self {
            mode,
            palette: Palette::of(tokens),
        }
    }

    pub fn is_dark(&self) -> bool {
        self.mode == Mode::Dark
    }
}

pub trait ActiveQuiver {
    fn quiver(&self) -> &QuiverTheme;
}

impl ActiveQuiver for App {
    fn quiver(&self) -> &QuiverTheme {
        self.global::<QuiverTheme>()
    }
}

pub fn install(
    cx: &mut App,
    mode: Mode,
    tokens: &Tokens,
) {
    if !cx.has_global::<Theme>() {
        gpui_component::init(cx);
    }
    let quiver = QuiverTheme::new(mode, tokens);
    cx.set_global(quiver);
    let theme = Theme::global_mut(cx);
    theme.mode = component_mode(mode);
    theme.font_family = FontFamily::Sans.family().into();
    theme.mono_font_family = FontFamily::Mono.family().into();
    theme.radius = px(Radius::CONTROL);
    theme.radius_lg = px(Radius::POPOVER);
    paint_components(&mut theme.colors, &quiver.palette);
}

fn component_mode(mode: Mode) -> ThemeMode {
    match mode {
        Mode::Light => ThemeMode::Light,
        Mode::Dark => ThemeMode::Dark,
    }
}

fn paint_components(
    colors: &mut ThemeColor,
    palette: &Palette,
) {
    colors.background = palette.pane;
    colors.foreground = palette.foreground;
    colors.border = palette.line;
    colors.input = palette.line;
    colors.ring = palette.foreground;
    colors.caret = palette.foreground;
    colors.selection = palette.tint.opacity(SELECTION_OPACITY);
    colors.muted = palette.soft_strong;
    colors.muted_foreground = palette.muted_foreground;
    colors.accent = palette.soft;
    colors.accent_foreground = palette.foreground;
    colors.popover = palette.card;
    colors.popover_foreground = palette.foreground;
    colors.primary = palette.foreground;
    colors.primary_foreground = palette.pane;
    colors.scrollbar = Hsla::transparent_black();
    colors.scrollbar_thumb = palette.foreground.opacity(SCROLLBAR_OPACITY);
    colors.scrollbar_thumb_hover = palette.foreground.opacity(SCROLLBAR_HOVER_OPACITY);
}

pub fn window_root(
    view: impl Into<AnyView>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Root> {
    cx.new(|cx| Root::new(view, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::palette::hsla;

    #[test]
    fn the_palette_is_the_tokens_it_was_given() {
        for mode in [Mode::Light, Mode::Dark] {
            let tokens = Tokens::neutral(mode);
            let theme = QuiverTheme::new(mode, &tokens);
            assert_eq!(theme.palette.pane, hsla(tokens.pane));
            assert_eq!(theme.palette.dot_ok, hsla(tokens.signals.dot_ok));
            assert_eq!(theme.is_dark(), mode == Mode::Dark);
        }
    }
}
