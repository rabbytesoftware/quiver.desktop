use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, App, ClipboardItem, ElementId, Window};
use gpui_component::input::Copy;
use gpui_component::ActiveTheme;

use crate::text::flowing::flowing_look::FlowingLook;
use crate::text::flowing::flowing_piece::FlowingPiece;
use crate::text::flowing::flowing_words::FlowingWords;
use crate::text::flowing::marked_span::MarkedSpan;

const KEYS_OF_A_TEXT: &str = "TextView";

#[derive(IntoElement)]
pub struct FlowingText {
    id: ElementId,
    pieces: Rc<[FlowingPiece]>,
    look: FlowingLook,
}

impl FlowingText {
    pub fn new(
        id: impl Into<ElementId>,
        pieces: Rc<[FlowingPiece]>,
        look: FlowingLook,
    ) -> Self {
        Self {
            id: id.into(),
            pieces,
            look,
        }
    }
}

fn copy(
    pieces: &[FlowingPiece],
    marked: &MarkedSpan,
    cx: &mut App,
) {
    let text: String = pieces.iter().map(|piece| piece.text.as_ref()).collect();
    let words = text.get(marked.span()).unwrap_or_default();
    if !words.is_empty() {
        cx.write_to_clipboard(ClipboardItem::new_string(words.to_owned()));
    }
}

impl RenderOnce for FlowingText {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let marked = window.use_keyed_state(self.id.clone(), cx, |_, cx| MarkedSpan::new(cx));
        marked.update(cx, |marked, _| marked.follow(&self.pieces));
        let focus = marked.read(cx).focus.clone();
        let selector = self.id.to_string();
        let words = FlowingWords {
            pieces: self.pieces.clone(),
            look: self.look,
            marked: marked.clone(),
            mark_ink: cx.theme().selection,
        };
        div()
            .debug_selector(move || selector)
            .key_context(KEYS_OF_A_TEXT)
            .track_focus(&focus)
            .on_action(move |_: &Copy, _, cx| {
                let marked = marked.clone();
                marked.update(cx, |marked, cx| copy(&self.pieces, marked, cx));
            })
            .child(words)
    }
}
