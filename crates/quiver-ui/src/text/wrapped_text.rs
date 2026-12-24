use gpui::{
    point, px, size, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Size, Style, Window,
};

use crate::text::shaped_text::ShapedText;
use crate::text::text_look::TextLook;
use crate::text::text_row::TextRow;
use crate::text::tracked_text::TrackedText;

const ROUNDING: Pixels = px(0.5);

pub(super) struct WrappedText(pub TrackedText);

impl WrappedText {
    fn rows(
        &self,
        width: Pixels,
        shaped: &ShapedText,
        look: &TextLook,
        window: &Window,
    ) -> Vec<TextRow> {
        let spans = shaped.rows(Some(width));
        let most = self.0.most_rows(spans.len());
        let is_cut = most < spans.len();
        let mut rows: Vec<_> = spans.into_iter().take(most).map(TextRow::whole).collect();
        if let Some(last) = rows.last_mut().filter(|_| is_cut) {
            let room = width - ShapedText::ellipsis(look, window).width();
            *last = shaped.cut_from(last.span.start, room);
        }
        rows
    }
}

impl IntoElement for WrappedText {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for WrappedText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let text = self.0.clone();
        let look = text.look(window);
        let measure = move |known: Size<Option<Pixels>>,
                            available: Size<AvailableSpace>,
                            window: &mut Window,
                            _: &mut App| {
            let shaped = ShapedText::of(text.words(), &look, window);
            let rows = shaped.rows(known.width.or(offered(available.width, &shaped)));
            let widest = rows
                .iter()
                .map(|row| shaped.width_of(row))
                .fold(px(0.0), Pixels::max);
            let count = text.most_rows(rows.len()).max(1);
            size(
                known.width.unwrap_or(widest),
                look.line_height * count as f32,
            )
        };
        let layout = window.request_measured_layout(Style::default(), measure);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let look = self.0.look(window);
        let shaped = ShapedText::of(self.0.words(), &look, window);
        let rows = self.rows(bounds.size.width + ROUNDING, &shaped, &look, window);
        for (index, row) in rows.into_iter().enumerate() {
            let above = look.line_height * index as f32;
            let corner = bounds.origin + point(px(0.0), above);
            shaped.paint_row(row, corner, &look, window);
        }
    }
}

fn offered(
    width: AvailableSpace,
    shaped: &ShapedText,
) -> Option<Pixels> {
    match width {
        AvailableSpace::Definite(width) => Some(width),
        AvailableSpace::MinContent => Some(shaped.longest_word()),
        AvailableSpace::MaxContent => None,
    }
}
