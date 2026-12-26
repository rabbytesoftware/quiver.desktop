use gpui::{Hsla, Rgba};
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
            pub(crate) glass: Option<SidebarGlass>,
        }

        impl Palette {
            pub(crate) fn of(tokens: &Tokens) -> Self {
                let signals: &Signals = &tokens.signals;
                Self {
                    $($token: hsla(tokens.$token),)+
                    $($signal: hsla(signals.$signal),)+
                    glass: None,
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
        self.glass
            .map_or(wash, |glass| hsla(glass.wash(color_of(wash))))
    }
}
