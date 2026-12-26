use gpui::{AnyElement, App, Pixels, Point, Window};

use crate::surfaces::layers::ids_around::IdsAround;

pub(crate) struct Late {
    pub element: AnyElement,
    pub offset: Point<Pixels>,
    pub priority: usize,
    pub around: IdsAround,
}

impl Late {
    pub(crate) fn prepaint(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (element, offset) = (&mut self.element, self.offset);
        self.around.restore(window, &mut |window| {
            window.with_absolute_element_offset(offset, |window| element.prepaint(window, cx));
        });
    }

    pub(crate) fn paint(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) {
        let element = &mut self.element;
        let paint = &mut |window: &mut Window| element.paint(window, cx);
        self.around.restore(window, paint);
    }
}
