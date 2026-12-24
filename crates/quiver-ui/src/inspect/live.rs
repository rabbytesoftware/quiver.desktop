use std::sync::{Mutex, MutexGuard, PoisonError};

use gpui::{SharedString, WindowId};

use super::painted::Painted;
use super::Node;

static PAINTED: Mutex<Painted> = Mutex::new(Painted::nothing());

fn painted() -> MutexGuard<'static, Painted> {
    PAINTED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn begin_frame(
    window: WindowId,
    title: impl Into<SharedString>,
) {
    painted().begin(window, title.into());
}

pub fn settle(window: WindowId) {
    painted().settle(window);
}

pub fn forget(window: WindowId) {
    painted().forget(window);
}

pub fn frame() -> u64 {
    painted().frames()
}

pub(super) fn record(
    window: WindowId,
    node: Node,
) {
    painted().record(window, node);
}

pub fn snapshot() -> Vec<Node> {
    painted().nodes().cloned().collect()
}

pub fn find(id: &str) -> Option<Node> {
    painted().nodes().find(|node| node.id == id).cloned()
}

pub fn window_over(id: &str) -> Option<WindowId> {
    painted().window_over(id)
}

pub fn title_over(id: &str) -> Option<SharedString> {
    painted().title_over(id)
}
