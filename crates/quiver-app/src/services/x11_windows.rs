use std::collections::HashMap;

use gpui::{AnyWindowHandle, App, Global, WindowId};
use quiver_platform::linux::opened_window;

#[derive(Default)]
pub(crate) struct X11Windows(HashMap<WindowId, u32>);

impl Global for X11Windows {}

impl X11Windows {
    pub fn remember(
        window: AnyWindowHandle,
        cx: &mut App,
    ) {
        let open: Vec<_> = cx
            .windows()
            .iter()
            .map(AnyWindowHandle::window_id)
            .collect();
        let windows = &mut cx.default_global::<Self>().0;
        let known: Vec<_> = windows.values().copied().collect();
        windows.retain(|known, _| open.contains(known));
        let Some(opened) = opened_window(&known) else {
            return log::warn!("a window opened that the X server doesn't show");
        };
        windows.insert(window.window_id(), opened);
    }

    pub fn of(
        window: WindowId,
        cx: &App,
    ) -> Option<u32> {
        cx.try_global::<Self>()?.0.get(&window).copied()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Empty, TestAppContext};

    use super::*;

    #[gpui::test]
    fn a_window_that_was_not_found_has_no_id_and_stops_nothing(cx: &mut TestAppContext) {
        let [known, other] = [(); 2].map(|()| cx.add_window(|_, _| Empty).window_id());
        cx.update(|cx| {
            assert_eq!(X11Windows::of(known, cx), None);
            cx.default_global::<X11Windows>().0.insert(known, 7);
            let found = [known, other].map(|window| X11Windows::of(window, cx));
            assert_eq!(found, [Some(7), None]);
        });
    }
}
