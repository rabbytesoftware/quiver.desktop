mod kind;
#[cfg(feature = "inspect")]
mod live;
mod node;
#[cfg(feature = "inspect")]
mod painted;
#[cfg(feature = "inspect")]
mod painted_window;
#[cfg(not(feature = "inspect"))]
mod stub;

use gpui::prelude::*;
use gpui::{canvas, px, SharedString};

pub use kind::Kind;
#[cfg(feature = "inspect")]
pub use live::{begin_frame, find, forget, frame, settle, snapshot, title_over, window_over};
pub use node::Node;

#[cfg(feature = "inspect")]
use live::record;
#[cfg(not(feature = "inspect"))]
use stub::record;

pub fn probe(
    id: impl Into<SharedString>,
    kind: Kind,
    label: impl Into<SharedString>,
    enabled: bool,
    state: impl Into<SharedString>,
) -> impl IntoElement {
    let (id, label, state) = (id.into(), label.into(), state.into());
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, window, _| {
            let node = Node {
                id,
                kind,
                label,
                enabled,
                x: f32::from(bounds.origin.x),
                y: f32::from(bounds.origin.y),
                w: f32::from(bounds.size.width),
                h: f32::from(bounds.size.height),
                state,
            };
            record(window.window_handle().window_id(), node);
        },
    )
    .absolute()
    .top(px(0.0))
    .left(px(0.0))
    .size_full()
}
