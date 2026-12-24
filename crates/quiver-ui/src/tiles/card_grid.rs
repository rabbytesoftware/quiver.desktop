use std::rc::Rc;

use gpui::{
    point, px, relative, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Length, Pixels, Size, Style,
    Window,
};

use crate::style::tab_place::keyboard_holder::has_one;

const COLUMN_GAP: f32 = 14.0;
const ROW_GAP: f32 = 22.0;
const ROWS_AROUND: usize = 1;
const NARROWEST_CARD: f32 = 190.0;

type BuildFn = Box<dyn Fn(usize, f32, &mut Window, &mut App) -> AnyElement>;
type HeightFn = Rc<dyn Fn(f32) -> f32>;

pub struct CardGrid {
    id: ElementId,
    count: usize,
    columns: usize,
    height_of: HeightFn,
    build: BuildFn,
}

impl CardGrid {
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        columns: usize,
        height_of: impl Fn(f32) -> f32 + 'static,
        build: impl Fn(usize, f32, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            columns,
            height_of: Rc::new(height_of),
            build: Box::new(build),
        }
    }

    fn height(
        width: Pixels,
        count: usize,
        wanted: usize,
        height_of: &HeightFn,
    ) -> Pixels {
        let columns = columns_that_fit(wanted, width);
        let rows = count.div_ceil(columns);
        let card = height_of(card_width(width, columns));
        px((rows as f32 * (card + ROW_GAP) - ROW_GAP).max(0.0))
    }

    fn cards_to_draw(
        &self,
        holder: Option<usize>,
        bounds: Bounds<Pixels>,
        view: Bounds<Pixels>,
        columns: usize,
        pitch: f32,
    ) -> Vec<usize> {
        let row_at = |place: Pixels| (f32::from(place - bounds.top()) / pitch).max(0.0) as usize;
        let first = row_at(view.top()).saturating_sub(ROWS_AROUND);
        let last = row_at(view.bottom()) + ROWS_AROUND;
        let end = self.count.min((last + 1) * columns);
        let in_view = (first * columns).min(end)..end;
        let out_of_view = holder.filter(|card| *card < self.count && !in_view.contains(card));
        in_view.chain(out_of_view).collect()
    }

    fn draw(
        &self,
        holder: Option<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Vec<AnyElement>, Option<usize>) {
        let columns = columns_that_fit(self.columns, bounds.size.width);
        let width = card_width(bounds.size.width, columns);
        let height = (self.height_of)(width);
        let view = window.content_mask().bounds;
        let room = size(width, height).map(|side| AvailableSpace::Definite(px(side)));
        let (mut cards, mut has_the_keyboard) = (Vec::new(), None);
        for index in self.cards_to_draw(holder, bounds, view, columns, height + ROW_GAP) {
            let (row, column) = (index / columns, index % columns);
            let left = px(column as f32 * (width + COLUMN_GAP));
            let top = px(row as f32 * (height + ROW_GAP));
            let is_the_holder = has_one(cx, |cx| {
                let mut card = (self.build)(index, width, window, cx);
                card.prepaint_as_root(bounds.origin + point(left, top), room, window, cx);
                cards.push(card);
            });
            has_the_keyboard = has_the_keyboard.or(is_the_holder.then_some(index));
        }
        (cards, has_the_keyboard)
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
        Some(self.id.clone())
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
        let (count, wanted) = (self.count, self.columns);
        let height_of = self.height_of.clone();
        let whole_row = Style {
            size: size(relative(1.0).into(), Length::Auto),
            ..Style::default()
        };
        let measure = move |known: Size<Option<Pixels>>,
                            available: Size<AvailableSpace>,
                            _: &mut Window,
                            _: &mut App| {
            let width = known.width.unwrap_or(offered(available.width));
            size(width, Self::height(width, count, wanted, &height_of))
        };
        (window.request_measured_layout(whole_row, measure), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        window.with_optional_element_state(id, |holder, window| {
            let holder = holder.map(Option::unwrap_or_default);
            let (cards, holder) = self.draw(holder.flatten(), bounds, window, cx);
            (cards, Some(holder))
        })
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

fn columns_that_fit(
    wanted: usize,
    width: Pixels,
) -> usize {
    let fit = (f32::from(width) + COLUMN_GAP) / (NARROWEST_CARD + COLUMN_GAP);
    (fit.floor() as usize).clamp(1, wanted.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_page_drops_columns_before_the_cards_get_too_small() {
        for (wanted, width, columns) in [
            (3, 1152.0, 3),
            (3, 598.0, 3),
            (3, 597.0, 2),
            (4, 1152.0, 4),
            (4, 801.0, 3),
            (4, 200.0, 1),
            (4, 10.0, 1),
            (0, 1152.0, 1),
        ] {
            let fit = columns_that_fit(wanted, px(width));
            assert_eq!(fit, columns, "{wanted} in {width}");
        }
    }
}
