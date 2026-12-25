use gpui::{Hsla, Rgba};
use quiver_theme::{Color, Signals, Tokens};

pub(crate) fn hsla(color: Color) -> Hsla {
    Rgba {
        r: color.r,
        g: color.g,
        b: color.b,
        a: color.a,
    }
    .into()
}

macro_rules! palette {
    (tokens: $($token:ident),+; signals: $($signal:ident),+ $(;)?) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct Palette {
            $(pub $token: Hsla,)+
            $(pub $signal: Hsla,)+
        }

        impl Palette {
            pub(crate) fn of(tokens: &Tokens) -> Self {
                let signals: &Signals = &tokens.signals;
                Self {
                    $($token: hsla(tokens.$token),)+
                    $($signal: hsla(signals.$signal),)+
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
