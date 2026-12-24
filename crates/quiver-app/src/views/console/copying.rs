use gpui::{Action, AppContext, ClipboardItem, Context, Entity, EntityInputHandler, Window};
use quiver_platform::clock::offset_ms;
use quiver_state::console::{selected_text, ConsoleEntry, EntryText};
use quiver_ui::InputState;

use super::ConsoleDock;

#[cfg(windows)]
pub(super) const LINE_END: &str = "\r\n";
#[cfg(not(windows))]
pub(super) const LINE_END: &str = "\n";

impl ConsoleDock {
    pub(super) fn select_nothing(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.drag = None;
        self.controller.state.select_nothing();
        cx.notify();
    }

    pub(super) fn copy<A: Action>(
        &mut self,
        _: &A,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected(cx).is_none() {
            return;
        }
        cx.stop_propagation();
        self.copy_the_selection(cx);
    }

    pub(super) fn prompt_moved(
        &mut self,
        _: Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.has_the_prompt_a_selection(window, cx) && self.selected(cx).is_some() {
            self.select_nothing(cx);
        }
    }

    pub(super) fn has_the_prompt_a_selection(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let selected = self
            .input
            .update(cx, |input, cx| input.selected_text_range(true, window, cx));
        selected.is_some_and(|text| !text.range.is_empty())
    }

    pub(super) fn copy_the_selection(
        &self,
        cx: &mut Context<Self>,
    ) {
        let Some(selected) = self.selected(cx) else {
            return;
        };
        let state = &self.controller.state;
        let (entries, opened) = (state.selected_entries().to_vec(), state.expanded_id);
        let translator = self.app.read(cx).translator;
        let written = cx.background_spawn(async move {
            let text_of =
                |entry: &ConsoleEntry| EntryText::of(entry, opened, offset_ms, &translator);
            selected_text(&selected, &entries, text_of, LINE_END)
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
