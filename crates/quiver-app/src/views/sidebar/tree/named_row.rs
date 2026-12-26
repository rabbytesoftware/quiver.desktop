use gpui::{Context, FocusHandle, Window};

use super::super::Sidebar;

pub(in crate::views::sidebar) struct NamedRow {
    pub folder: String,
    pub focus: FocusHandle,
}

impl NamedRow {
    pub(super) fn of(
        folder: &str,
        cx: &Context<Sidebar>,
    ) -> Self {
        Self {
            folder: folder.to_owned(),
            focus: cx.focus_handle().tab_stop(true),
        }
    }
}

impl Sidebar {
    pub(in crate::views::sidebar) fn finish_naming_at_its_row(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.finish_naming(cx);
        if let Some(row) = &self.named_row {
            window.focus(&row.focus);
        }
    }
}
