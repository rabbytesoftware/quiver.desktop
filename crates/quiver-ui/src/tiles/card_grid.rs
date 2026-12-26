use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gpui::{
    point, px, relative, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Length, Pixels, Size, Style,
    Window,
};

use crate::style::tab_place::keyboard_holder::the_holder;
use crate::tiles::card_rows::{CardRows, ROW_GAP};

const COLUMN_GAP: f32 = 14.0;
const ROWS_AROUND: usize = 1;
const BESIDE_THE_HOLDER: usize = 1;
const NARROWEST_CARD: f32 = 190.0;

type BuildFn = Box<dyn Fn(usize, f32, &mut Window, &mut App) -> AnyElement>;
type IsItFn = Box<dyn Fn(&ElementId, usize) -> bool>;
type HeightFn = Rc<dyn Fn(usize, f32, &mut Window, &mut App) -> f32>;

type Measured = Rc<RefCell<Option<(f32, CardRows)>>>;

pub struct CardGrid {
    count: usize,
    columns: usize,
    height_of: HeightFn,
    build: BuildFn,
    is_it: Option<IsItFn>,
}

impl CardGrid {
    pub const ROW_GAP: f32 = ROW_GAP;

    pub fn new(
        count: usize,
        columns: usize,
        height_of: impl Fn(usize, f32, &mut Window, &mut App) -> f32 + 'static,
        build: impl Fn(usize, f32, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            count,
            columns,
            height_of: Rc::new(height_of),
            build: Box::new(build),
            is_it: None,
        }
    }

    pub fn recognising(
        mut self,
        is_it: impl Fn(&ElementId, usize) -> bool + 'static,
    ) -> Self {
        self.is_it = Some(Box::new(is_it));
        self
    }

    fn cards_to_draw(
        &self,
        bounds: Bounds<Pixels>,
        view: Bounds<Pixels>,
        columns: usize,
        rows: &CardRows,
        cx: &App,
    ) -> BTreeSet<usize> {
        let row_at = |place: Pixels| rows.row_at(f32::from(place - bounds.top()));
        let first = row_at(view.top()).saturating_sub(ROWS_AROUND);
        let last = row_at(view.bottom()) + ROWS_AROUND;
        let end = self.count.min((last + 1) * columns);
        let mut cards: BTreeSet<usize> = ((first * columns).min(end)..end).collect();
        cards.extend((0..self.count).next());
        cards.extend((0..self.count).next_back());
        if let Some(holder) = self.holder(&cards, cx) {
            let after = self.count.min(holder + BESIDE_THE_HOLDER + 1);
            cards.extend(holder.saturating_sub(BESIDE_THE_HOLDER)..after);
        }
        cards
    }

    fn holder(
        &self,
        in_view: &BTreeSet<usize>,
        cx: &App,
    ) -> Option<usize> {
        let (is_it, holder) = (self.is_it.as_ref()?, the_holder(cx)?);
        let nearest_first = in_view.iter().copied().chain(0..self.count);
        nearest_first.into_iter().find(|card| is_it(holder, *card))
    }
}

impl IntoElement for CardGrid {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for CardGrid {
    type RequestLayoutState = Measured;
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
    ) -> (LayoutId, Measured) {
        let (count, wanted) = (self.count, self.columns);
        let height_of = self.height_of.clone();
        let measured = Measured::default();
        let kept = measured.clone();
        let whole_row = Style {
            size: size(relative(1.0).into(), Length::Auto),
            ..Style::default()
        };
        let measure = move |known: Size<Option<Pixels>>,
                            available: Size<AvailableSpace>,
                            window: &mut Window,
                            cx: &mut App| {
            let width = known.width.unwrap_or(offered(available.width));
            let columns = columns_that_fit(wanted, width);
            let card = card_width(width, columns);
            let rows = CardRows::of(count, columns, |index| height_of(index, card, window, cx));
            let height = px(rows.bottom());
            kept.replace(Some((card, rows)));
            size(width, height)
        };
        (window.request_measured_layout(whole_row, measure), measured)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        measured: &mut Measured,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let columns = columns_that_fit(self.columns, bounds.size.width);
        let width = card_width(bounds.size.width, columns);
        let measured = measured.take().filter(|(card, _)| *card == width);
        let rows = measured.map(|(_, rows)| rows).unwrap_or_else(|| {
            let height_of = &self.height_of;
            CardRows::of(self.count, columns, |index| {
                height_of(index, width, window, cx)
            })
        });
        let view = window.content_mask().bounds;
        self.cards_to_draw(bounds, view, columns, &rows, cx)
            .into_iter()
            .map(|index| {
                let (top, height) = rows.top_and_height(index);
                let left = (index % columns) as f32 * (width + COLUMN_GAP);
                let room = size(width, height).map(|side| AvailableSpace::Definite(px(side)));
                let mut card = (self.build)(index, width, window, cx);
                card.prepaint_as_root(bounds.origin + point(px(left), px(top)), room, window, cx);
                card
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Measured,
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
