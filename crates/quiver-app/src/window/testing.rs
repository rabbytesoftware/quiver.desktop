use gpui::App;
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};

pub fn wear(
    cx: &mut App,
    mode: Mode,
) {
    let tokens = Tokens::neutral(mode, Backing::Opaque);
    quiver_ui::install(cx, mode, Backing::Opaque, &tokens);
}
