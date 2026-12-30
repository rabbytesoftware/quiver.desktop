use std::collections::HashMap;

use gpui::{App, Global, Window, WindowId};

use crate::style::tab_place::came_from::CameFrom;
use crate::surfaces::alerts::open_alerts::has_an_alert;

#[derive(Default)]
struct KeptFocus(HashMap<WindowId, CameFrom>);

impl Global for KeptFocus {}

pub fn is_behind_an_alert(
    window: &Window,
    cx: &App,
) -> bool {
    let id = window.window_handle().window_id();
    has_an_alert(id, cx) || kept_focus(id, cx).is_some()
}

pub(crate) fn kept_focus(
    window: WindowId,
    cx: &App,
) -> Option<CameFrom> {
    cx.try_global::<KeptFocus>()?.0.get(&window).cloned()
}

pub(super) fn keep_focus(
    window: &mut Window,
    cx: &mut App,
) {
    let Some(came_from) = CameFrom::now(window, cx) else {
        return;
    };
    let id = window.window_handle().window_id();
    cx.default_global::<KeptFocus>().0.insert(id, came_from);
    window.blur();
}

pub(super) fn give_focus_back(
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    if has_an_alert(id, cx) {
        return;
    }
    let kept = kept_focus(id, cx);
    forget_focus(id, cx);
    let kept = kept.filter(|_| window.focused(cx).is_none());
    if let Some(left) = kept.and_then(|kept| kept.what_is_left(window, cx)) {
        window.focus(&left);
    }
}

pub(super) fn forget_focus(
    window: WindowId,
    cx: &mut App,
) {
    cx.default_global::<KeptFocus>().0.remove(&window);
}
