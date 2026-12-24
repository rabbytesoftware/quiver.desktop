use std::cell::RefCell;

use gpui::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Point, Window,
};

thread_local! {
    static NESTED: RefCell<Vec<Vec<Late>>> = const { RefCell::new(Vec::new()) };
}

struct Late {
    element: AnyElement,
    offset: Point<Pixels>,
    priority: usize,
}

fn inside_a_layer() -> bool {
    NESTED.with(|n| !n.borrow().is_empty())
}

pub fn layer(child: impl IntoElement) -> Layer {
    Layer {
        content: Some(Content::new(child.into_any_element()).into_any_element()),
        priority: 0,
    }
}

pub struct Layer {
    content: Option<AnyElement>,
    priority: usize,
}

impl Layer {
    pub fn with_priority(
        mut self,
        priority: usize,
    ) -> Self {
        self.priority = priority;
        self
    }
}

impl IntoElement for Layer {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Layer {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = self.content.as_mut().map(|c| c.request_layout(window, cx));
        (
            layout.unwrap_or_else(|| window.request_layout(gpui::Style::default(), [], cx)),
            (),
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let Some(element) = self.content.take() else {
            return;
        };
        let offset = window.element_offset();
        if inside_a_layer() {
            NESTED.with(|n| {
                if let Some(level) = n.borrow_mut().last_mut() {
                    level.push(Late {
                        element,
                        offset,
                        priority: self.priority,
                    });
                }
            });
        } else {
            window.defer_draw(element, offset, self.priority);
        }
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

struct Content {
    child: AnyElement,
}

impl Content {
    fn new(child: AnyElement) -> Self {
        Self { child }
    }
}

impl IntoElement for Content {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Content {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        NESTED.with(|n| n.borrow_mut().push(Vec::new()));
        self.child.prepaint(window, cx);
        let mut nested = NESTED.with(|n| n.borrow_mut().pop()).unwrap_or_default();
        nested.sort_by_key(|l| l.priority);
        nested
            .into_iter()
            .map(|mut late| {
                window.with_absolute_element_offset(late.offset, |window| {
                    late.element.prepaint(window, cx)
                });
                late.element
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        nested: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
        for element in nested {
            element.paint(window, cx);
        }
    }
}
