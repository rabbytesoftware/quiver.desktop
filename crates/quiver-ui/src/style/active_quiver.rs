use gpui::App;

use crate::style::quiver_theme::QuiverTheme;

pub trait ActiveQuiver {
    fn quiver(&self) -> &QuiverTheme;
}

impl ActiveQuiver for App {
    fn quiver(&self) -> &QuiverTheme {
        self.global::<QuiverTheme>()
    }
}
