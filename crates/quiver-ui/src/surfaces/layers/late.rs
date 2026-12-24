use gpui::{AnyElement, App, Pixels, Point, Window};

pub(crate) struct Late {
    pub element: AnyElement,
    pub offset: Point<Pixels>,
    pub priority: usize,
}

impl Late {
    pub(crate) fn prepaint(
        mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        window
            .with_absolute_element_offset(self.offset, |window| self.element.prepaint(window, cx));
        self.element
    }
}
