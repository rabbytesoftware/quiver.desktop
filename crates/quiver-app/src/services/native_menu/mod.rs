#[cfg(target_os = "linux")]
mod gtk_menu;
mod record;
#[cfg(not(target_os = "linux"))]
mod system_menu;

use quiver_platform::Tone;
#[cfg(not(target_os = "linux"))]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(target_os = "linux")]
use gtk_menu as shown_by;
pub use record::{record, MenuRecord};
#[cfg(not(target_os = "linux"))]
use system_menu as shown_by;

#[derive(Clone)]
pub enum MenuEntry {
    Item(String),
    Separator,
}

pub enum Picked {
    Item(usize),
    Dismissed,
    Unavailable,
}

#[derive(Clone, Copy)]
pub struct MenuAnchor {
    #[cfg(not(target_os = "linux"))]
    raw: Option<RawWindowHandle>,
}

unsafe impl Send for MenuAnchor {}

impl MenuAnchor {
    #[cfg(not(target_os = "linux"))]
    pub fn of(window: &gpui::Window) -> Self {
        Self {
            raw: HasWindowHandle::window_handle(window)
                .ok()
                .map(|h| h.as_raw()),
        }
    }

    #[cfg(target_os = "linux")]
    pub fn of(_: &gpui::Window) -> Self {
        Self {}
    }
}

pub async fn popup(
    anchor: MenuAnchor,
    entries: Vec<MenuEntry>,
    cx: &gpui::AsyncApp,
) -> Picked {
    let tone = cx
        .update(|cx| crate::window::tone(cx))
        .unwrap_or(Tone::Light);
    shown_by::popup(anchor, entries, tone, cx).await
}
