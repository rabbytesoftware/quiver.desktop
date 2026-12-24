use std::ops::Range;
use std::rc::Rc;

use gpui::{
    point, px, relative, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Length, Pixels, Size, Style,
    Window,
};

const COLUMN_GAP: f32 = 14.0;
const ROW_GAP: f32 = 22.0;
const ROWS_AROUND: usize = 1;

type BuildFn = Box<dyn Fn(usize, f32, &mut Window, &mut App) -> AnyElement>;
type HeightFn = Rc<dyn Fn(f32) -> f32>;

pub struct CardGrid {
    count: usize,
    columns: usize,
    height_of: HeightFn,
    build: BuildFn,
}

impl CardGrid {
    pub fn new(
        count: usize,
        columns: usize,
        height_of: impl Fn(f32) -> f32 + 'static,
        build: impl Fn(usize, f32, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            count,
            columns: columns.max(1),
            height_of: Rc::new(height_of),
            build: Box::new(build),
        }
    }

    fn height(
        width: Pixels,
        rows: usize,
        columns: usize,
        height_of: &HeightFn,
    ) -> Pixels {
        let card = height_of(card_width(width, columns));
        px((rows as f32 * (card + ROW_GAP) - ROW_GAP).max(0.0))
    }

    fn cards_in_view(
        &self,
        bounds: Bounds<Pixels>,
        view: Bounds<Pixels>,
        pitch: f32,
    ) -> Range<usize> {
        let row_at = |place: Pixels| (f32::from(place - bounds.top()) / pitch).max(0.0) as usize;
        let first = row_at(view.top()).saturating_sub(ROWS_AROUND);
        let last = row_at(view.bottom()) + ROWS_AROUND;
        let end = self.count.min((last + 1) * self.columns);
        (first * self.columns).min(end)..end
    }
}

impl IntoElement for CardGrid {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for CardGrid {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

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
        let (columns, height_of) = (self.columns, self.height_of.clone());
        let rows = self.count.div_ceil(columns);
        let whole_row = Style {
            size: size(relative(1.0).into(), Length::Auto),
            ..Style::default()
        };
        let measure = move |known: Size<Option<Pixels>>,
                            available: Size<AvailableSpace>,
                            _: &mut Window,
                            _: &mut App| {
            let width = known.width.unwrap_or(offered(available.width));
            size(width, Self::height(width, rows, columns, &height_of))
        };
        (window.request_measured_layout(whole_row, measure), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let width = card_width(bounds.size.width, self.columns);
        let height = (self.height_of)(width);
        let view = window.content_mask().bounds;
        let room = size(width, height).map(|side| AvailableSpace::Definite(px(side)));
        self.cards_in_view(bounds, view, height + ROW_GAP)
            .map(|index| {
                let (row, column) = (index / self.columns, index % self.columns);
                let left = px(column as f32 * (width + COLUMN_GAP));
                let top = px(row as f32 * (height + ROW_GAP));
                let mut card = (self.build)(index, width, window, cx);
                card.prepaint_as_root(bounds.origin + point(left, top), room, window, cx);
                card
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        cards: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for card in cards {
            card.paint(window, cx);
        }
    }
}

fn offered(width: AvailableSpace) -> Pixels {
    match width {
        AvailableSpace::Definite(width) => width,
        AvailableSpace::MinContent | AvailableSpace::MaxContent => px(0.0),
    }
}

fn card_width(
    width: Pixels,
    columns: usize,
) -> f32 {
    let gaps = COLUMN_GAP * (columns - 1) as f32;
    ((f32::from(width) - gaps) / columns as f32).max(0.0)
}
