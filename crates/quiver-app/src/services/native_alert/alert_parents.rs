use std::collections::HashMap;

use gpui::{AnyWindowHandle, App, Global, WindowId};
use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};

use crate::services::{Arrival, ParentHandle};

#[derive(Default)]
pub(crate) struct AlertParents(HashMap<WindowId, ParentHandle>);

impl Global for AlertParents {}

impl AlertParents {
    pub fn remember(
        window: AnyWindowHandle,
        arrival: Arrival,
        cx: &mut App,
    ) {
        let arrived = window.update(cx, |_, window, _| arrival.of(window));
        let Ok(Some(parent)) = arrived else {
            return log::warn!("the alerts of a window will not lie over it");
        };
        let open: Vec<_> = cx
            .windows()
            .iter()
            .map(AnyWindowHandle::window_id)
            .collect();
        let parents = &mut cx.default_global::<Self>().0;
        parents.retain(|known, _| open.contains(known));
        parents.insert(window.window_id(), parent);
    }

    pub(super) fn x11_window(
        window: WindowId,
        cx: &App,
    ) -> Option<u32> {
        let parent = cx.try_global::<Self>()?.0.get(&window)?;
        match parent.window_handle().ok()?.as_raw() {
            RawWindowHandle::Xlib(handle) => handle.window.try_into().ok(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Empty, TestAppContext};

    use super::*;

    #[gpui::test]
    fn a_window_whose_place_is_not_known_has_no_parent_and_stops_nothing(cx: &mut TestAppContext) {
        let [known, other] = [(); 2].map(|()| cx.add_window(|_, _| Empty).window_id());
        cx.update(|cx| {
            assert_eq!(AlertParents::x11_window(known, cx), None);
            let parents = &mut cx.default_global::<AlertParents>().0;
            parents.insert(known, ParentHandle::nowhere());
            for window in [known, other] {
                assert_eq!(AlertParents::x11_window(window, cx), None);
            }
        });
    }
}
