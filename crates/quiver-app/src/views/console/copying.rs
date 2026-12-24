use gpui::{Action, AppContext, ClipboardItem, Context, Window};
use quiver_platform::clock::offset_ms;
use quiver_state::console::{selected_text, EntryText};

use super::ConsoleDock;

impl ConsoleDock {
    pub(super) fn select_nothing(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.controller.state.select_nothing();
        cx.notify();
    }

    pub(super) fn copy<A: Action>(
        &mut self,
        _: &A,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.controller.state.selected().is_none() {
            return;
        }
        cx.stop_propagation();
        self.copy_the_selection(cx);
    }

    pub(super) fn copy_the_selection(
        &self,
        cx: &mut Context<Self>,
    ) {
        let state = &self.controller.state;
        let Some(selected) = state.selected() else {
            return;
        };
        let (entries, opened) = (state.selected_entries().to_vec(), state.expanded_id);
        let translator = self.app.read(cx).translator;
        let written = cx.background_spawn(async move {
            selected_text(&selected, &entries, |entry| {
                EntryText::of(entry, opened, offset_ms, &translator)
            })
        });
        cx.spawn(async move |_, cx| {
            let text = written.await;
            let copied = cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string(text)));
            if copied.is_err() {
                log::debug!("the app was gone before the console's text was copied");
            }
        })
        .detach();
    }
}
