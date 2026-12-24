use gpui::{ElementId, SharedString};

pub fn child_id(
    parent: &ElementId,
    part: impl Into<SharedString>,
) -> ElementId {
    ElementId::from((parent.clone(), part))
}
