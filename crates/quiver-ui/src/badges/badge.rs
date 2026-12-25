use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, ElementId, FontWeight, SharedString, Window};
use quiver_theme::Radius;

use crate::badges::badge_tone::BadgeTone;
use crate::spinners::glyph_kind::GlyphKind;
use crate::spinners::status_glyph::StatusGlyph;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 22.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 6.0;
const TEXT: f32 = 11.0;

#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    kept_end: Option<SharedString>,
    tone: BadgeTone,
    glyph: Option<(ElementId, GlyphKind)>,
    children: Vec<AnyElement>,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            kept_end: None,
            tone: BadgeTone::default(),
            glyph: None,
            children: Vec::new(),
        }
    }

    pub fn keeping_end(
        mut self,
        end: Option<String>,
    ) -> Self {
        self.kept_end = end.map(Into::into);
        self
    }

    pub fn tone(
        mut self,
        tone: BadgeTone,
    ) -> Self {
        self.tone = tone;
        self
    }

    pub fn glyph(
        mut self,
        id: impl Into<ElementId>,
        kind: GlyphKind,
    ) -> Self {
        self.glyph = Some((id.into(), kind));
        self
    }
}

impl ParentElement for Badge {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Badge {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let text = self.tone.text(&palette);
        let glyph = self
            .glyph
            .map(|(id, kind)| StatusGlyph::new(id, kind).color(text));
        let label = CutText::new(self.label).keeping_end(self.kept_end);
        div()
            .relative()
            .flex()
            .flex_none()
            .max_w_full()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::BADGE))
            .bg(palette.card)
            .text_color(text)
            .text_size(px(TEXT))
            .font_weight(FontWeight::SEMIBOLD)
            .shadow(elevation::chip())
            .children(glyph)
            .child(div().min_w_0().child(label))
            .children(self.children)
    }
}
