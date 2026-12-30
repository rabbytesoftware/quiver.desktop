use gpui::{black, white, Hsla, Rgba};
use quiver_theme::{Color, SidebarGlass, Signals, Tokens};

pub(crate) fn hsla(color: Color) -> Hsla {
    Rgba {
        r: color.r,
        g: color.g,
        b: color.b,
        a: color.a,
    }
    .into()
}

fn color_of(paint: Hsla) -> Color {
    let Rgba { r, g, b, a } = paint.into();
    Color::rgba(r, g, b, a)
}

macro_rules! palette {
    (tokens: $($token:ident),+; signals: $($signal:ident),+ $(;)?) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct Palette {
            $(pub $token: Hsla,)+
            $(pub $signal: Hsla,)+
            pub(crate) sidebar_glass: Option<SidebarGlass>,
            pub(crate) rail_glass: Option<SidebarGlass>,
        }

        impl Palette {
            pub(crate) fn of(tokens: &Tokens) -> Self {
                let signals: &Signals = &tokens.signals;
                Self {
                    $($token: hsla(tokens.$token),)+
                    $($signal: hsla(signals.$signal),)+
                    sidebar_glass: None,
                    rail_glass: None,
                }
            }
        }
    };
}

palette!(
    tokens: ground, pane, solid, card, foreground, muted_foreground, line, soft, soft_strong, tint,
        tint_foreground, block, block_deep, on_white, console, sidebar_foreground, sidebar_muted_foreground,
        sidebar_line, sidebar_soft, sidebar_soft_strong, sidebar_selected,
        sidebar_selected_foreground, sidebar_selected_muted_foreground, sidebar_tab,
        sidebar_tab_foreground, drop_line;
    signals: destructive, attention, warning, positive, negative, dot_ok, dot_off, dot_warn, dot_attention, notice,
        level_low, level_medium, level_high, level_warning;
);

impl Palette {
    pub(crate) fn on_glass(
        &self,
        wash: Hsla,
    ) -> Hsla {
        on(self.sidebar_glass, wash)
    }

    pub(crate) fn on_the_rail(
        &self,
        wash: Hsla,
    ) -> Hsla {
        on(self.rail_glass, wash)
    }
}

fn on(
    glass: Option<SidebarGlass>,
    wash: Hsla,
) -> Hsla {
    glass.map_or(wash, |glass| hsla(glass.wash(color_of(wash))))
}

pub(crate) fn behind(ink: Hsla) -> Hsla {
    if ink == white() {
        return black();
    }
    white()
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::{Backing, SpaceTheme};
    use quiver_theme::{conditions, Mode, WindowCoat};

    use super::*;

    #[test]
    fn a_wash_changes_only_where_it_stands_on_glass() {
        let look = conditions(Mode::Dark, Backing::Translucent);
        let coat = WindowCoat::painted(&SpaceTheme::default(), look);
        let glass = SidebarGlass::behind(&coat, look);
        let tokens = Tokens::neutral(Mode::Dark, Backing::Translucent);
        let floating = Palette {
            rail_glass: glass,
            ..Palette::of(&tokens)
        };
        let docked = Palette {
            sidebar_glass: glass,
            ..floating
        };
        let wash = floating.sidebar_line;
        let on_glass = hsla(glass.unwrap().wash(color_of(wash)));
        assert_ne!(on_glass, wash);
        for (palette, sidebar) in [(floating, wash), (docked, on_glass)] {
            let washes = (palette.on_glass(wash), palette.on_the_rail(wash));
            assert_eq!(washes, (sidebar, on_glass));
        }
    }

    #[test]
    fn what_stands_behind_an_ink_never_takes_contrast_from_it() {
        use quiver_theme::art::Surface;
        use quiver_theme::contrast;

        const WASHES: [f32; 3] = [0.22, 0.34, 0.5];
        for bytes in [
            [230, 80, 80],
            [29, 172, 208],
            [250, 230, 130],
            [29, 99, 237],
        ] {
            let ground = Surface::flat(Color::from_bytes(bytes));
            let bare = contrast(ground.ink(), ground.bottom());
            for wash in WASHES {
                let wash = color_of(behind(hsla(ground.ink())).opacity(wash));
                let washed = contrast(ground.ink(), wash.over(ground.bottom()));
                assert!(washed >= bare, "{bytes:?}: {washed} under {bare}");
            }
        }
    }
}
