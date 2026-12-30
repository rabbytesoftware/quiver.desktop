use gpui::{px, AnyView, App, AppContext, Entity, Hsla, Window};
use gpui_component::highlighter::HighlightTheme;
use gpui_component::theme::{Theme, ThemeColor, ThemeMode};
use gpui_component::Root;
use quiver_theme::gradient::Backing;
use quiver_theme::{FontFamily, Mode, Radius, SidebarGlass, Tokens};

use crate::presses::forget_unfinished_presses;
use crate::style::quiver_theme::QuiverTheme;
use crate::surfaces::alerts::alert_guard::AlertGuard;
use crate::surfaces::modals::tab_keys::bind_tab_keys;

pub const READING_OPACITY: f32 = 0.78;
const SELECTION_OPACITY: f32 = 0.3;
const SCROLLBAR_OPACITY: f32 = 0.2;
const SCROLLBAR_HOVER_OPACITY: f32 = 0.3;

pub fn install(
    cx: &mut App,
    mode: Mode,
    backing: Backing,
    tokens: &Tokens,
) {
    if !cx.has_global::<Theme>() {
        gpui_component::init(cx);
        bind_tab_keys(cx);
        forget_unfinished_presses(cx);
    }
    let quiver = QuiverTheme::new(mode, backing, tokens);
    cx.set_global(quiver);
    let theme = Theme::global_mut(cx);
    theme.mode = component_mode(mode);
    theme.font_family = FontFamily::Sans.family().into();
    theme.mono_font_family = FontFamily::Mono.family().into();
    theme.radius = px(Radius::CONTROL);
    theme.radius_lg = px(Radius::POPOVER);
    theme.highlight_theme = match mode {
        Mode::Light => HighlightTheme::default_light(),
        Mode::Dark => HighlightTheme::default_dark(),
    };
    paint_components(&mut theme.colors, &quiver);
}

pub fn put_on_glass(
    cx: &mut App,
    sidebar: Option<SidebarGlass>,
    rail: Option<SidebarGlass>,
) {
    let palette = &mut cx.global_mut::<QuiverTheme>().palette;
    palette.sidebar_glass = sidebar;
    palette.rail_glass = rail;
}

fn component_mode(mode: Mode) -> ThemeMode {
    match mode {
        Mode::Light => ThemeMode::Light,
        Mode::Dark => ThemeMode::Dark,
    }
}

fn paint_components(
    colors: &mut ThemeColor,
    quiver: &QuiverTheme,
) {
    let palette = &quiver.palette;
    colors.background = behind_everything(quiver);
    colors.foreground = palette.foreground;
    colors.border = palette.line;
    colors.input = palette.line;
    colors.ring = palette.foreground;
    colors.caret = palette.foreground;
    colors.selection = palette.tint.opacity(SELECTION_OPACITY);
    colors.muted = palette.soft_strong;
    colors.muted_foreground = palette.muted_foreground;
    colors.accent = palette.soft_strong;
    colors.secondary_active = palette.line;
    colors.link = palette.foreground.opacity(READING_OPACITY);
    colors.accent_foreground = palette.foreground;
    colors.popover = palette.card;
    colors.popover_foreground = palette.foreground;
    colors.primary = palette.foreground;
    colors.primary_foreground = palette.solid;
    colors.scrollbar = Hsla::transparent_black();
    colors.scrollbar_thumb = palette.foreground.opacity(SCROLLBAR_OPACITY);
    colors.scrollbar_thumb_hover = palette.foreground.opacity(SCROLLBAR_HOVER_OPACITY);
}

fn behind_everything(quiver: &QuiverTheme) -> Hsla {
    if quiver.backing.is_see_through() {
        return Hsla::transparent_black();
    }
    quiver.palette.solid
}

pub fn window_root(
    view: impl Into<AnyView>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Root> {
    let view = view.into();
    let guarded = cx.new(|cx| AlertGuard::around(view, window, cx));
    cx.new(|cx| Root::new(guarded, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::palette::hsla;

    #[gpui::test]
    fn the_window_s_root_paints_nothing_over_a_see_through_window(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            for backing in [Backing::Opaque, Backing::Translucent, Backing::Untinted] {
                let tokens = Tokens::neutral(Mode::Dark, backing);
                install(cx, Mode::Dark, backing, &tokens);
                let wanted = match backing {
                    Backing::Opaque => hsla(tokens.solid),
                    Backing::Translucent | Backing::Untinted => Hsla::transparent_black(),
                };
                assert_eq!(Theme::global(cx).colors.background, wanted, "{backing:?}");
            }
        });
    }
}
