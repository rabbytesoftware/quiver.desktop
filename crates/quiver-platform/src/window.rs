#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSpec {
    pub title: &'static str,
    pub width: u32,
    pub height: u32,
    pub min_width: u32,
    pub min_height: u32,
    pub resizable: bool,
    pub background_throttling_disabled: bool,
    pub macos_overlay_titlebar: bool,
}

pub const TITLEBAR_ROW: f32 = 34.;

impl WindowSpec {
    pub fn overlay_titlebar(&self) -> bool {
        cfg!(target_os = "macos") && self.macos_overlay_titlebar
    }
}

pub const ARROW_WINDOW: WindowSpec = WindowSpec {
    title: "Quiver",
    width: 900,
    height: 580,
    min_width: 480,
    min_height: 360,
    resizable: true,
    background_throttling_disabled: true,
    macos_overlay_titlebar: true,
};

pub const MAIN_WINDOW: WindowSpec = WindowSpec {
    title: "Quiver",
    width: 1200,
    height: 800,
    min_width: 800,
    min_height: 600,
    resizable: true,
    background_throttling_disabled: true,
    macos_overlay_titlebar: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_the_window_the_tauri_build_declared() {
        assert_eq!((MAIN_WINDOW.width, MAIN_WINDOW.height), (1200, 800));
        assert_eq!((MAIN_WINDOW.min_width, MAIN_WINDOW.min_height), (800, 600));
        assert_eq!(MAIN_WINDOW.title, "Quiver");
    }

    #[test]
    fn an_arrow_s_window_is_the_one_on_the_board() {
        assert_eq!((ARROW_WINDOW.width, ARROW_WINDOW.height), (900, 580));
    }
}
