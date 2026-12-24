use gpui::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Window,
};

use crate::surfaces::layers::ids_around::IdsAround;
use crate::surfaces::layers::late::Late;
use crate::surfaces::layers::layer_content::LayerContent;
use crate::surfaces::layers::nesting;

pub fn layer(child: impl IntoElement) -> Layer {
    Layer {
        content: Some(LayerContent::new(child.into_any_element()).into_any_element()),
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
        let late = Late {
            element,
            offset: window.element_offset(),
            priority: self.priority,
            around: IdsAround::here(window),
        };
        if let Some(late) = nesting::hold(late) {
            window.defer_draw(late.element, late.offset, late.priority);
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
