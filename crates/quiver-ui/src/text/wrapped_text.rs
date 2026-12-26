use std::ops::Range;

use gpui::prelude::*;
use gpui::{
    div, point, px, size, App, AvailableSpace, Bounds, Div, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Size, Style, TextAlign, Window,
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
        let room = width - ShapedText::ellipsis(look, window).width();
        let within = |span: Range<usize>| match shaped.width_of(&span) > width {
            true => shaped.cut_from(span.start, room),
            false => TextRow::whole(span),
        };
        let mut rows: Vec<_> = spans.into_iter().take(most).map(within).collect();
        if let Some(last) = rows.last_mut().filter(|_| is_cut) {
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
            let rows = shaped.rows(
                known
                    .width
                    .or(offered(available.width, &shaped))
                    .map(rounded),
            );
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
        let rows = self.rows(rounded(bounds.size.width), &shaped, &look, window);
        let ellipsis = ShapedText::ellipsis(&look, window).width();
        let row_width = |row: &TextRow| match row.is_cut {
            true => shaped.width_of(&row.span) + ellipsis,
            false => shaped.width_of(&row.span),
        };
        for (index, row) in rows.into_iter().enumerate() {
            let above = look.line_height * index as f32;
            let left = before(look.style.text_align, bounds.size.width - row_width(&row));
            let corner = bounds.origin + point(left, above);
            shaped.paint_row(row, corner, &look, window);
        }
    }
}

pub(crate) fn wrapping_box() -> Div {
    div().flex().flex_col().min_w_0()
}

pub(super) fn rounded(width: Pixels) -> Pixels {
    width + ROUNDING
}

fn before(
    align: TextAlign,
    left_over: Pixels,
) -> Pixels {
    let left_over = left_over.max(px(0.0));
    match align {
        TextAlign::Left => px(0.0),
        TextAlign::Center => left_over / 2.0,
        TextAlign::Right => left_over,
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{black, Context, TestAppContext};

    use super::*;

    const ROOM: f32 = 397.0;
    const LINE: f32 = 40.0;
    const SMALLEST: f32 = 20.0;
    const STEP: f32 = 0.13;
    const SIZES: usize = 200;

    struct Watched {
        text: WrappedText,
        place: Rc<Cell<Bounds<Pixels>>>,
        rows: Rc<Cell<usize>>,
    }

    impl IntoElement for Watched {
        type Element = Self;

        fn into_element(self) -> Self {
            self
        }
    }

    impl Element for Watched {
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
            cx: &mut App,
        ) -> (LayoutId, ()) {
            self.text.request_layout(None, None, window, cx)
        }

        fn prepaint(
            &mut self,
            _: Option<&GlobalElementId>,
            _: Option<&InspectorElementId>,
            bounds: Bounds<Pixels>,
            _: &mut (),
            window: &mut Window,
            _: &mut App,
        ) {
            let look = self.text.0.look(window);
            let shaped = ShapedText::of(self.text.0.words(), &look, window);
            let rows = self
                .text
                .rows(rounded(bounds.size.width), &shaped, &look, window);
            self.place.set(bounds);
            self.rows.set(rows.len());
        }

        fn paint(
            &mut self,
            _: Option<&GlobalElementId>,
            _: Option<&InspectorElementId>,
            _: Bounds<Pixels>,
            _: &mut (),
            _: &mut (),
            _: &mut Window,
            _: &mut App,
        ) {
        }
    }

    type Around = fn(Div) -> Div;

    const ALONE: Around = |title| {
        let words = div().w(px(ROOM)).flex().flex_col();
        words.child(title).child("below")
    };
    const BESIDE_A_BANNER: Around = |title| {
        let line = "a description that is long enough for two rows beside a banner";
        let line = TrackedText::new(line, SMALLEST, SMALLEST, 0.0, black()).wrap();
        let words = div().flex().flex_col().flex_1().min_w_0();
        let words = words.child(title).child(wrapping_box().child(line));
        let banner = div().flex_none().w(px(ROOM)).h(px(ROOM));
        let card = div().flex().w_full().child(words).child(banner);
        let card = div().w_full().max_w(px(2.0 * ROOM)).child(card);
        let page = div().flex().flex_col().flex_1().min_w_0().child(card);
        div().flex().size_full().child(page)
    };

    struct Names {
        around: Around,
        name: &'static str,
        size: f32,
        place: Rc<Cell<Bounds<Pixels>>>,
        rows: Rc<Cell<usize>>,
        kept: Rc<Cell<Bounds<Pixels>>>,
    }

    impl Names {
        fn title(&self) -> Div {
            let text = TrackedText::new(self.name, self.size, LINE, -0.045 * self.size, black());
            let watched = Watched {
                text: WrappedText(text.wrap()),
                place: self.place.clone(),
                rows: self.rows.clone(),
            };
            let kept = self.kept.clone();
            div()
                .flex()
                .items_center()
                .on_children_prepainted(move |places, _, _| kept.set(places[0]))
                .child(wrapping_box().child(watched))
        }
    }

    impl Render for Names {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            (self.around)(self.title())
        }
    }

    #[gpui::test]
    fn the_rows_that_are_painted_have_their_place(cx: &mut TestAppContext) {
        const NAMES: [&str; 3] = [
            "Terraria Server",
            "Minecraft Server Of The North",
            "Grafana",
        ];
        let cards = [ALONE, BESIDE_A_BANNER];
        let shown = NAMES.map(|name| cards.map(|around| (name, around)));
        for (name, around) in shown.into_iter().flatten() {
            for step in 0..SIZES {
                let size = SMALLEST + STEP * step as f32;
                let (place, kept) = (Rc::new(Cell::default()), Rc::new(Cell::default()));
                let rows = Rc::new(Cell::new(0));
                let shown = Names {
                    around,
                    name,
                    size,
                    place: place.clone(),
                    rows: rows.clone(),
                    kept: kept.clone(),
                };
                cx.add_window_view(|_, _| shown);
                let painted = px(LINE) * rows.get() as f32;
                let seen = (place.get().size.height, kept.get().size.height);
                assert_eq!(seen, (painted, painted), "{name} at {size}");
            }
        }
    }

    #[test]
    fn a_row_stands_where_the_text_is_aligned() {
        let seen = [TextAlign::Left, TextAlign::Center, TextAlign::Right]
            .map(|align| [8.0, -0.5].map(|left_over| before(align, px(left_over))));
        let expected = [[0.0, 0.0], [4.0, 0.0], [8.0, 0.0]];
        assert_eq!(seen, expected.map(|row| row.map(px)));
    }
}
