use gpui::{EntityId, FocusHandle};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DrawnControl {
    pub focus: FocusHandle,
    pub view: EntityId,
}
