use std::collections::HashMap;
use std::rc::Rc;

use gpui::{App, AppContext as _, Entity, Global, Window, WindowId};

use super::backing::Backing;
use super::window_care::{Kept, WindowCare};

type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

struct OpenWindow {
    care: Entity<WindowCare>,
    on_close: OnClose,
}

#[derive(Default)]
struct OpenWindows(HashMap<WindowId, OpenWindow>);

impl Global for OpenWindows {}

pub(super) fn tend(
    window: &mut Window,
    cx: &mut App,
    (kept, backing): (Kept, Backing),
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) {
    let care = cx.new(|cx| WindowCare::new(kept, backing, window, cx));
    let tended = OpenWindow {
        care,
        on_close: Rc::new(on_close),
    };
    let id = window.window_handle().window_id();
    cx.default_global::<OpenWindows>().0.insert(id, tended);
    window.on_window_should_close(cx, |window, cx| {
        let_go(window, cx);
        true
    });
}

pub fn close_window(
    window: &mut Window,
    cx: &mut App,
) {
    let_go(window, cx);
    window.remove_window();
}

fn let_go(
    window: &mut Window,
    cx: &mut App,
) {
    let id = window.window_handle().window_id();
    let Some(open) = cx.default_global::<OpenWindows>().0.remove(&id) else {
        return;
    };
    open.care.read(cx).remember();
    (open.on_close)(window, cx);
}

pub(super) fn forget_closed(cx: &mut App) {
    let open: Vec<WindowId> = cx
        .windows()
        .iter()
        .map(|window| window.window_id())
        .collect();
    cx.default_global::<OpenWindows>()
        .0
        .retain(|id, _| open.contains(id));
}

pub(super) fn remember_all(cx: &mut App) {
    let cares: Vec<_> = cx
        .default_global::<OpenWindows>()
        .0
        .values()
        .map(|open| open.care.clone())
        .collect();
    for care in cares {
        care.read(cx).remember();
    }
}
