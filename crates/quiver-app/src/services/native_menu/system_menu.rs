use std::time::Duration;

use muda::{
    CheckMenuItem, ContextMenu, IsMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem,
};
use quiver_platform::Tone;
use raw_window_handle::RawWindowHandle;

use super::{record, MenuAnchor, MenuEntry, Picked};

const LOOKS_FOR_A_CHOICE: usize = 20;
const BETWEEN_LOOKS: Duration = Duration::from_millis(25);

pub async fn popup(
    anchor: MenuAnchor,
    entries: Vec<MenuEntry>,
    tone: Tone,
    cx: &gpui::AsyncApp,
) -> Picked {
    let Some(window) = anchor.raw() else {
        return Picked::Unavailable;
    };
    let menu = Menu::new();
    let ids = fill(&menu, &entries);
    while MenuEvent::receiver().try_recv().is_ok() {}
    wear(&menu, tone);
    record::opened(&entries);
    let shown = show(&menu, window);
    record::closed();
    if !shown {
        return Picked::Unavailable;
    }
    for _ in 0..LOOKS_FOR_A_CHOICE {
        if let Some(position) = chosen(&ids) {
            return Picked::Item(position);
        }
        cx.background_executor().timer(BETWEEN_LOOKS).await;
    }
    Picked::Dismissed
}

fn fill(
    menu: &Menu,
    entries: &[MenuEntry],
) -> Vec<MenuId> {
    entries.iter().map(|entry| add(menu, entry)).collect()
}

fn add(
    menu: &Menu,
    entry: &MenuEntry,
) -> MenuId {
    match entry {
        MenuEntry::Item(label) => append(menu, &MenuItem::new(label, true, None)),
        MenuEntry::Checked(label) => append(menu, &CheckMenuItem::new(label, true, true, None)),
        MenuEntry::Separator => append(menu, &PredefinedMenuItem::separator()),
    }
}

fn append(
    menu: &Menu,
    item: &impl IsMenuItem,
) -> MenuId {
    menu.append(item).ok();
    item.id().clone()
}

fn chosen(ids: &[MenuId]) -> Option<usize> {
    MenuEvent::receiver()
        .try_iter()
        .find_map(|event| ids.iter().position(|id| *id == event.id))
}

fn show(
    menu: &Menu,
    window: RawWindowHandle,
) -> bool {
    match window {
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(handle) => unsafe {
            menu.show_context_menu_for_nsview(handle.ns_view.as_ptr().cast(), None)
        },
        #[cfg(target_os = "windows")]
        RawWindowHandle::Win32(handle) => unsafe {
            menu.show_context_menu_for_hwnd(handle.hwnd.get(), None)
        },
        _ => false,
    }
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
