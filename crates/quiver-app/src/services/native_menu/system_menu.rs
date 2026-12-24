use std::time::Duration;

use muda::{ContextMenu, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use quiver_platform::Tone;
use raw_window_handle::RawWindowHandle;

use super::{record, MenuAnchor, MenuEntry, Picked};

pub async fn popup(
    anchor: MenuAnchor,
    entries: Vec<MenuEntry>,
    tone: Tone,
    cx: &gpui::AsyncApp,
) -> Picked {
    let Some(raw) = anchor.raw else {
        return Picked::Unavailable;
    };
    let menu = Menu::new();
    let mut ids = Vec::new();
    for (ix, entry) in entries.iter().enumerate() {
        match entry {
            MenuEntry::Item(label) => {
                let item = MenuItem::new(label, true, None);
                ids.push((item.id().clone(), ix));
                let _ = menu.append(&item);
            }
            MenuEntry::Separator => {
                let _ = menu.append(&PredefinedMenuItem::separator());
            }
        }
    }
    while MenuEvent::receiver().try_recv().is_ok() {}
    wear(&menu, tone);
    record::opened(&entries);
    let shown = unsafe {
        match raw {
            #[cfg(target_os = "macos")]
            RawWindowHandle::AppKit(h) => {
                menu.show_context_menu_for_nsview(h.ns_view.as_ptr() as _, None)
            }
            #[cfg(target_os = "windows")]
            RawWindowHandle::Win32(h) => menu.show_context_menu_for_hwnd(h.hwnd.get(), None),
            _ => false,
        }
    };
    record::closed();
    if !shown {
        return Picked::Unavailable;
    }
    for _ in 0..20 {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if let Some((_, ix)) = ids.iter().find(|(id, _)| *id == event.id) {
                return Picked::Item(*ix);
            }
        }
        cx.background_executor()
            .timer(Duration::from_millis(25))
            .await;
    }
    Picked::Dismissed
}

#[cfg(target_os = "macos")]
fn wear(
    menu: &Menu,
    tone: Tone,
) {
    if let Some(menu) = std::ptr::NonNull::new(menu.ns_menu()) {
        unsafe { quiver_platform::macos::wear_menu(menu, tone) };
    }
}

#[cfg(windows)]
fn wear(
    _: &Menu,
    tone: Tone,
) {
    quiver_platform::windows::wear_menus(tone);
}
