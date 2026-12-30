use gpui::prelude::*;
use gpui::{AnyElement, Entity, StyleRefinement};

use crate::style::tab_place::place_node::PlaceNode;
use crate::style::tab_place::TabPlace;

const BEFORE_EVERY_GROUP: isize = isize::MIN;

pub struct Kept<E> {
    place: Entity<TabPlace>,
    container: E,
    order: isize,
}

impl<E> Kept<E> {
    pub(crate) fn new(
        place: Entity<TabPlace>,
        container: E,
    ) -> Self {
        Self {
            place,
            container,
            order: 0,
        }
    }

    pub fn before_every_group(mut self) -> Self {
        self.order = BEFORE_EVERY_GROUP;
        self
    }
}

impl<E: Styled> Styled for Kept<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.container.style()
    }
}

impl<E: ParentElement> ParentElement for Kept<E> {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.container.extend(elements);
    }
}

impl<E: IntoElement> IntoElement for Kept<E> {
    type Element = PlaceNode;

    fn into_element(self) -> PlaceNode {
        PlaceNode {
            place: self.place,
            container: self.container.into_any_element(),
            order: self.order,
            holder: None,
        }
    }
}
