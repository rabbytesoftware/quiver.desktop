use gpui::{Context, FocusHandle, Window};

use super::super::Sidebar;

pub(in crate::views::sidebar) struct NamedRow {
    pub folder: String,
    pub focus: FocusHandle,
    is_key_down: bool,
}

impl NamedRow {
    pub(super) fn of(
        folder: &str,
        cx: &Context<Sidebar>,
    ) -> Self {
        Self {
            folder: folder.to_owned(),
            focus: cx.focus_handle().tab_stop(true),
            is_key_down: false,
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
        if let Some(row) = &mut self.named_row {
            row.is_key_down = true;
            window.focus(&row.focus);
        }
    }

    pub(super) fn key_let_go(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let row = self.named_row.as_mut();
        if row.is_some_and(|row| std::mem::take(&mut row.is_key_down)) {
            cx.stop_propagation();
        }
    }
}
