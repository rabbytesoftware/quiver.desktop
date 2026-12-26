mod note_tone;

use gpui::prelude::*;
use gpui::{div, px, App, SharedString, Window};
use quiver_ui::{words, ActiveQuiver};

pub use note_tone::NoteTone;

const GAP_BELOW: f32 = 14.0;
const TEXT: f32 = 12.5;
const LINE: f32 = 18.125;

#[derive(IntoElement)]
pub struct Note {
    text: SharedString,
    tone: NoteTone,
}

impl Note {
    pub fn new(
        text: impl Into<SharedString>,
        tone: NoteTone,
    ) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}

impl RenderOnce for Note {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let ink = match self.tone {
            NoteTone::Plain => palette.muted_foreground,
            NoteTone::Failure => palette.destructive,
        };
        div()
            .mb(px(GAP_BELOW))
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .text_color(ink)
            .child(words(self.text))
    }
}
