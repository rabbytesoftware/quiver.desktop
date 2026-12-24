mod closing;
mod quitting;

use std::sync::Arc;

use gpui::{AnyWindowHandle, Empty, TestAppContext};
use quiver_state::persistence::InMemoryKeyValueStore;
use quiver_theme::Mode;

use super::backing::Backing;
use super::open_windows::tend;
use super::window_care::{Kept, Upkeep};

fn open(
    cx: &mut TestAppContext,
    (store, key): (&Arc<InMemoryKeyValueStore>, &str),
    on_close: impl Fn() + 'static,
) -> AnyWindowHandle {
    cx.update(|cx| quiver_ui::install(cx, Mode::Light));
    let window: AnyWindowHandle = cx.add_window(|_, _| Empty).into();
    let kept = Kept {
        store: store.clone(),
        key: key.to_owned(),
    };
    let upkeep = Upkeep {
        kept,
        backing: Backing::Opaque,
        pages: None,
    };
    window
        .update(cx, |_, window, cx| {
            tend(window, cx, upkeep, move |_, _| on_close());
        })
        .unwrap();
    window
}
