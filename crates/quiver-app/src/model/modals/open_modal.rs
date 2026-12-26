use gpui::{AnyView, SharedString};

pub(super) struct OpenModal {
    pub(super) id: SharedString,
    pub(super) view: AnyView,
    pub(super) host: Option<String>,
}
