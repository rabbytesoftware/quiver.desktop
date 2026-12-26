mod attach;
mod commands;
mod driver;
mod input;
mod logs;
#[cfg(any(test, not(target_os = "linux")))]
mod no_os_mouse;
#[cfg(target_os = "linux")]
mod os_mouse;
mod refusal;
mod screenshot;
mod target;

use gpui::{
    canvas, deferred, px, AnyWindowHandle, App, IntoElement, Styled as _, Window, WindowId,
};
use quiver_e2e::server::{serve, BridgeHandles};
use quiver_ui::inspect;
use serde_json::Value;
use std::sync::{Arc, LazyLock};
use tokio::sync::watch;

pub use attach::attach;
pub use logs::logged;
#[cfg(not(target_os = "linux"))]
use no_os_mouse as os_mouse;

pub type StateSnapshot = Arc<dyn Fn() -> Value + Send + Sync>;

static HANDLES: LazyLock<BridgeHandles> = LazyLock::new(BridgeHandles::new);

pub fn signal(name: &str) {
    HANDLES.signals.raise(name);
}

pub fn state_changed() {
    HANDLES.states.send_modify(|revision| *revision += 1);
}

pub fn frame_painted(
    window: &Window,
    title: &str,
) {
    inspect::begin_frame(window.window_handle().window_id(), title.to_owned());
    signal("first-frame");
    tree_changed();
}

pub fn window_closed(window: WindowId) {
    inspect::forget(window);
    tree_changed();
}

fn tree_changed() {
    HANDLES.frames.send_replace(inspect::frame());
}

pub fn settle_marker() -> impl IntoElement {
    let settle = canvas(
        |_, _, _| (),
        |_, (), window, _| {
            inspect::settle(window.window_handle().window_id());
            tree_changed();
        },
    );
    deferred(settle.absolute().size(px(0.))).with_priority(usize::MAX)
}

fn enters(cx: &mut App) -> watch::Receiver<u64> {
    let (heard, enters) = watch::channel(0);
    cx.intercept_keystrokes(move |event, _, _| {
        if event.keystroke.key == driver::ENTER {
            heard.send_modify(|count| *count += 1);
        }
    })
    .detach();
    enters
}

pub(crate) fn start(
    cx: &mut App,
    window: AnyWindowHandle,
    runtime: tokio::runtime::Handle,
    state: StateSnapshot,
) {
    let Some(port) = std::env::var(quiver_e2e::protocol::PORT_ENV)
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
    else {
        return;
    };
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let driver = Arc::new(driver::GpuiDriver::new(
        tx,
        state,
        HANDLES.frames.subscribe(),
        enters(cx),
    ));
    runtime.spawn(async move {
        if let Err(e) = serve(port, driver, HANDLES.clone()).await {
            log::error!("e2e bridge stopped: {e}");
        }
    });
    commands::run(cx, window, rx);
}
