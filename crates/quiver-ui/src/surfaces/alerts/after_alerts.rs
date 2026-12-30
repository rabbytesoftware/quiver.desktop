use std::cell::RefCell;
use std::rc::Rc;

use gpui::{AnyWindowHandle, App, Subscription, Window};

use crate::surfaces::alerts::open_alerts::{has_an_alert, on_changed_alerts};

type Turn = Box<dyn FnOnce(&mut Window, &mut App)>;

pub fn after_alerts(
    window: &Window,
    cx: &mut App,
    turn: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    let turn: Rc<RefCell<Option<Turn>>> = Rc::new(RefCell::new(Some(Box::new(turn))));
    let waiting = Rc::<RefCell<Option<Subscription>>>::default();
    let (handle, ended) = (window.window_handle(), waiting.clone());
    let changed = move |cx: &mut App| {
        if has_an_alert(handle.window_id(), cx) {
            return;
        }
        if let Some(turn) = turn.take() {
            take(turn, handle, cx);
        }
        ended.take();
    };
    waiting.replace(Some(on_changed_alerts(cx, changed)));
}

fn take(
    turn: Turn,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let taken = window.update(cx, |_, window, cx| turn(window, cx));
    if taken.is_err() {
        log::debug!("the window closed before its alert had ended");
    }
}
