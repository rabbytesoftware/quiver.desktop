use gpui::{FocusHandle, Global};

#[derive(Default)]
pub(super) struct KeyWentDownOn(pub Option<FocusHandle>);

impl Global for KeyWentDownOn {}
