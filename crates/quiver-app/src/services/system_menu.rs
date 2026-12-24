use gpui::{App, Window};
use quiver_ui::{ActiveQuiver as _, MenuLine, PickFn, SystemMenu};

use crate::services::native_menu::{popup, MenuAnchor, MenuEntry, Picked};
use crate::services::tone_of;

pub struct NativeMenu;

impl SystemMenu for NativeMenu {
    fn open(
        &self,
        lines: Vec<MenuLine>,
        on_pick: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let anchor = MenuAnchor::of(window);
        let tone = tone_of(cx.quiver().mode);
        let entries = lines.into_iter().map(entry).collect();
        let shown = window.spawn(cx, async move |cx| {
            match popup(anchor, entries, tone, cx).await {
                Picked::Item(index) => cx.update(|window, cx| on_pick(index, window, cx)).ok(),
                Picked::Dismissed => None,
                Picked::Unavailable => {
                    log::warn!("the system menu could not be shown");
                    None
                }
            }
        });
        shown.detach();
    }
}

fn entry(line: MenuLine) -> MenuEntry {
    match line {
        MenuLine::Item(label) => MenuEntry::Item(label.into()),
        MenuLine::Checked(label) => MenuEntry::Checked(label.into()),
        MenuLine::Separator => MenuEntry::Separator,
    }
}
