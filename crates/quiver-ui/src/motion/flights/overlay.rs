use std::cell::RefCell;
use std::rc::Rc;

use gpui::{AnyElement, App, AvailableSpace, Bounds, Div, IntoElement, Pixels, Window};

#[derive(Clone, Default)]
pub(super) struct Overlay(Rc<RefCell<Option<AnyElement>>>);

impl Overlay {
    pub fn new(drawn: Option<Div>) -> Self {
        let drawn = drawn.map(IntoElement::into_any_element);
        Self(Rc::new(RefCell::new(drawn)))
    }

    pub fn take(&self) -> Option<AnyElement> {
        self.0.borrow_mut().take()
    }

    pub fn prepaint(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let room = bounds.size.map(AvailableSpace::Definite);
        if let Some(drawn) = self.0.borrow_mut().as_mut() {
            drawn.prepaint_as_root(bounds.origin, room, window, cx);
        }
    }

    pub fn paint(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(drawn) = self.0.borrow_mut().as_mut() {
            drawn.paint(window, cx);
        }
    }
}
