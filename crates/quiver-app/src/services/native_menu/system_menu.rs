use std::time::Duration;

use gpui::{Pixels, Point};
use muda::dpi::{LogicalPosition, Position};
use muda::{
    CheckMenuItem, ContextMenu, IsMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem,
    Submenu,
};
use quiver_platform::Tone;
use quiver_ui::MenuLine;
use raw_window_handle::RawWindowHandle;

use super::fillable::Fillable;
use super::{record, MenuAnchor, Picked};

const LOOKS_FOR_A_CHOICE: usize = 20;
const ACCESS_KEY: char = '&';
const KEPT_AS_WRITTEN: &str = "&&";
const BETWEEN_LOOKS: Duration = Duration::from_millis(25);

pub async fn popup(
    anchor: MenuAnchor,
    lines: Vec<MenuLine>,
    tone: Tone,
    cx: &gpui::AsyncApp,
) -> Picked {
    let Some(window) = anchor.raw() else {
        return Picked::Unavailable;
    };
    let menu = Menu::new();
    let ids = fill(&menu, &lines);
    while MenuEvent::receiver().try_recv().is_ok() {}
    wear(&menu, tone);
    record::opened(&lines);
    let has_choice = show(&menu, window, anchor.in_window().map(position));
    record::closed();
    if let Some(answer) = without_a_choice(has_choice) {
        return answer;
    }
    for _ in 0..LOOKS_FOR_A_CHOICE {
        if let Some(position) = chosen(&ids) {
            return Picked::Item(position);
        }
        cx.background_executor().timer(BETWEEN_LOOKS).await;
    }
    Picked::Dismissed
}

fn without_a_choice(has_choice: Option<bool>) -> Option<Picked> {
    match has_choice {
        None => Some(Picked::Unavailable),
        Some(false) => Some(Picked::Dismissed),
        Some(true) => None,
    }
}

fn fill(
    menu: &dyn Fillable,
    lines: &[MenuLine],
) -> Vec<MenuId> {
    lines.iter().flat_map(|line| add(menu, line)).collect()
}

fn add(
    menu: &dyn Fillable,
    line: &MenuLine,
) -> Vec<MenuId> {
    match line {
        MenuLine::Heading(label) | MenuLine::Off(label) => {
            append(menu, &MenuItem::new(shown(label), false, None))
        }
        MenuLine::Item(label) => append(menu, &MenuItem::new(shown(label), true, None)),
        MenuLine::Checked(label) => {
            append(menu, &CheckMenuItem::new(shown(label), true, true, None))
        }
        MenuLine::Separator => append(menu, &PredefinedMenuItem::separator()),
        MenuLine::Submenu(label, lines) => {
            let submenu = Submenu::new(shown(label), true);
            let mut ids = append(menu, &submenu);
            ids.extend(fill(&submenu, lines));
            ids
        }
    }
}

fn shown(label: &str) -> String {
    label.replace(ACCESS_KEY, KEPT_AS_WRITTEN)
}

fn append(
    menu: &dyn Fillable,
    item: &dyn IsMenuItem,
) -> Vec<MenuId> {
    if let Err(error) = menu.add(item) {
        log::warn!("a line of the menu is missing: {error}");
    }
    vec![item.id().clone()]
}

fn chosen(ids: &[MenuId]) -> Option<usize> {
    MenuEvent::receiver()
        .try_iter()
        .find_map(|event| ids.iter().position(|id| *id == event.id))
}

fn position(corner: Point<Pixels>) -> Position {
    LogicalPosition::new(f64::from(corner.x), f64::from(corner.y)).into()
}

fn show(
    menu: &Menu,
    window: RawWindowHandle,
    position: Option<Position>,
) -> Option<bool> {
    let has_choice = match window {
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(handle) => unsafe {
            menu.show_context_menu_for_nsview(handle.ns_view.as_ptr().cast(), position)
        },
        #[cfg(target_os = "windows")]
        RawWindowHandle::Win32(handle) => unsafe {
            menu.show_context_menu_for_hwnd(handle.hwnd.get(), position)
        },
        _ => return None,
    };
    Some(has_choice)
}

#[cfg(target_os = "macos")]
fn wear(
    menu: &Menu,
    tone: Tone,
) {
    let menu = menu.ns_menu().cast::<quiver_platform::macos::SystemMenu>();
    if let Some(menu) = unsafe { menu.as_ref() } {
        menu.wear(tone);
    }
}

#[cfg(windows)]
fn wear(
    _: &Menu,
    tone: Tone,
) {
    quiver_platform::windows::wear_menus(tone);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_that_was_closed_without_a_choice_was_shown_all_the_same() {
        for (has_choice, wanted) in [
            (None, Some(Picked::Unavailable)),
            (Some(false), Some(Picked::Dismissed)),
            (Some(true), None),
        ] {
            assert_eq!(without_a_choice(has_choice), wanted, "{has_choice:?}");
        }
    }
}
