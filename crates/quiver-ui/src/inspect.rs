use gpui::SharedString;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Screen,
    Button,
    Input,
    Switch,
    Tab,
    MenuItem,
    Select,
    Slider,
    Dialog,
    Text,
    Other,
}

impl Kind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Screen => "screen",
            Kind::Button => "button",
            Kind::Input => "input",
            Kind::Switch => "switch",
            Kind::Tab => "tab",
            Kind::MenuItem => "menu-item",
            Kind::Select => "select",
            Kind::Slider => "slider",
            Kind::Dialog => "dialog",
            Kind::Text => "text",
            Kind::Other => "other",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: SharedString,
    pub kind: Kind,
    pub label: SharedString,
    pub enabled: bool,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub state: SharedString,
    pub frame: u64,
}

#[cfg(feature = "inspect")]
mod live {
    use super::Node;
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{LazyLock, Mutex};

    static FRAME: AtomicU64 = AtomicU64::new(0);
    static SETTLED: AtomicU64 = AtomicU64::new(0);
    static NODES: LazyLock<Mutex<BTreeMap<String, Node>>> =
        LazyLock::new(|| Mutex::new(BTreeMap::new()));

    pub fn begin_frame() -> u64 {
        FRAME.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn frame() -> u64 {
        FRAME.load(Ordering::SeqCst)
    }

    pub fn settle() {
        SETTLED.store(FRAME.load(Ordering::SeqCst), Ordering::SeqCst);
    }

    pub fn record(mut node: Node) {
        node.frame = frame();
        if let Ok(mut nodes) = NODES.lock() {
            nodes.insert(node.id.to_string(), node);
        }
    }

    pub fn snapshot() -> Vec<Node> {
        let current = frame();
        let keep_from = if SETTLED.load(Ordering::SeqCst) >= current {
            current
        } else {
            current.saturating_sub(1)
        };
        NODES
            .lock()
            .map(|nodes| {
                nodes
                    .values()
                    .filter(|n| n.frame >= keep_from)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn find(id: &str) -> Option<Node> {
        snapshot().into_iter().find(|n| n.id.as_ref() == id)
    }
}

#[cfg(feature = "inspect")]
pub use live::{begin_frame, find, frame, record, settle, snapshot};

#[cfg(not(feature = "inspect"))]
mod stub {
    use super::Node;

    #[inline(always)]
    pub fn begin_frame() -> u64 {
        0
    }
    #[inline(always)]
    pub fn frame() -> u64 {
        0
    }
    #[inline(always)]
    pub fn settle() {}
    #[inline(always)]
    pub fn record(_node: Node) {}
    #[inline(always)]
    pub fn snapshot() -> Vec<Node> {
        Vec::new()
    }
    #[inline(always)]
    pub fn find(_id: &str) -> Option<Node> {
        None
    }
}

#[cfg(not(feature = "inspect"))]
pub use stub::{begin_frame, find, frame, record, settle, snapshot};

pub fn probe(
    id: impl Into<SharedString>,
    kind: Kind,
    label: impl Into<SharedString>,
    enabled: bool,
    state: impl Into<SharedString>,
) -> impl gpui::IntoElement {
    use gpui::{canvas, px, Styled as _};
    let (id, label, state) = (id.into(), label.into(), state.into());
    canvas(
        |bounds, _, _| bounds,
        move |bounds, _, _, _| {
            record(Node {
                id: id.clone(),
                kind,
                label: label.clone(),
                enabled,
                x: f32::from(bounds.origin.x),
                y: f32::from(bounds.origin.y),
                w: f32::from(bounds.size.width),
                h: f32::from(bounds.size.height),
                state: state.clone(),
                frame: 0,
            });
        },
    )
    .absolute()
    .top(px(0.0))
    .left(px(0.0))
    .size_full()
}
