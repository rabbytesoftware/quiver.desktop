mod attach;
mod commands;
mod driver;
mod input;
mod logs;
mod os_mouse;
mod screenshot;

use gpui::{AnyWindowHandle, App};
use quiver_e2e::server::{serve, BridgeHandles};
use serde_json::Value;
use std::sync::{Arc, LazyLock};

pub use attach::attach;
pub use logs::install_logger;

pub type StateSnapshot = Arc<dyn Fn() -> Value + Send + Sync>;

static HANDLES: LazyLock<BridgeHandles> = LazyLock::new(BridgeHandles::new);

pub fn signal(name: &str) {
    HANDLES.signals.raise(name);
}

pub fn frame_painted() {
    let frame = quiver_ui::inspect::begin_frame();
    if frame == 1 {
        signal("first-frame");
    }
    HANDLES.frames.send_replace(frame);
}

fn frame_settled() {
    quiver_ui::inspect::settle();
    HANDLES.frames.send_replace(quiver_ui::inspect::frame());
}

pub fn settle_marker() -> impl gpui::IntoElement {
    use gpui::{canvas, deferred, px, Styled as _};
    deferred(
        canvas(|_, _, _| (), |_, _, _, _| frame_settled())
            .absolute()
            .size(px(0.)),
    )
    .with_priority(usize::MAX)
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
    let driver = Arc::new(driver::GpuiDriver::new(tx, state));
    runtime.spawn(async move {
        if let Err(e) = serve(port, driver, HANDLES.clone()).await {
            log::error!("e2e bridge stopped: {e}");
        }
    });
    commands::run(cx, window, rx);
}
