use gpui::{App, Window};
use quiver_ui::{ActiveQuiver as _, MenuLine, MenuPlace, PickFn, SystemMenu};

use crate::services::native_menu::{popup, MenuAnchor, Picked};
use crate::services::tone_of;

pub struct NativeMenu;

impl SystemMenu for NativeMenu {
    fn open(
        &self,
        place: MenuPlace,
        lines: Vec<MenuLine>,
        on_close: PickFn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let anchor = MenuAnchor::of(place, window);
        let tone = tone_of(cx.quiver().mode);
        let shown = window.spawn(cx, async move |cx| {
            let picked = match popup(anchor, lines, tone, cx).await {
                Picked::Item(line) => Some(line),
                Picked::Dismissed => None,
                Picked::Unavailable => {
                    log::warn!("the system menu could not be shown");
                    None
                }
            };
            cx.update(|window, cx| on_close(picked, window, cx)).ok();
        });
        shown.detach();
    }
}
