use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, ElementId, FocusHandle, KeyDownEvent, Window};
use quiver_theme::Radius;

use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::surfaces::edge::Edge;
use crate::surfaces::layers::layer::layer;

const PADDING: f32 = 16.0;
const GAP: f32 = 12.0;

type DismissFn = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    width: f32,
    focus: FocusHandle,
    on_dismiss: DismissFn,
    children: Vec<AnyElement>,
}

impl Popover {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        focus: &FocusHandle,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            width,
            focus: focus.clone(),
            on_dismiss: Rc::new(on_dismiss),
            children: Vec::new(),
        }
    }
}

impl ParentElement for Popover {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Popover {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let selector = self.id.to_string();
        let (pressed_outside, escaped) = (self.on_dismiss.clone(), self.on_dismiss);
        let card = div()
            .id(self.id)
            .debug_selector(move || selector)
            .track_focus(&self.focus)
            .occlude()
            .relative()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .w(px(self.width))
            .p(px(PADDING))
            .rounded(px(Radius::POPOVER))
            .bg(palette.card)
            .text_color(palette.foreground)
            .shadow(elevation::popover())
            .child(Edge::around(palette.line, Radius::POPOVER))
            .on_mouse_down_out(move |_, window, cx| pressed_outside(window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    escaped(window, cx);
                }
            })
            .children(self.children);
        layer(card)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{point, Context, Modifiers, TestAppContext, VisualTestContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    const WIDTH: f32 = 200.0;

    struct Shown {
        focus: FocusHandle,
        dismissed: Rc<Cell<usize>>,
    }

    impl Render for Shown {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let dismissed = self.dismissed.clone();
            let dismiss = move |_: &mut Window, _: &mut App| dismissed.set(dismissed.get() + 1);
            let popover = Popover::new("popover", WIDTH, &self.focus, dismiss).child("words");
            div().size_full().child(popover)
        }
    }

    fn shown(cx: &mut TestAppContext) -> (Rc<Cell<usize>>, &mut VisualTestContext) {
        let (mode, backing) = (Mode::Light, Backing::Opaque);
        cx.update(|cx| crate::install(cx, mode, backing, &Tokens::neutral(mode, backing)));
        let dismissed = Rc::new(Cell::new(0));
        let counted = dismissed.clone();
        let (_, window) = cx.add_window_view(move |window, cx| {
            let focus = cx.focus_handle();
            window.focus(&focus);
            Shown {
                focus,
                dismissed: counted,
            }
        });
        (dismissed, window)
    }

    #[gpui::test]
    fn escape_and_a_press_outside_dismiss_it_and_a_press_inside_does_not(cx: &mut TestAppContext) {
        let (dismissed, window) = shown(cx);
        let bounds = window.debug_bounds("popover").unwrap();
        window.simulate_click(bounds.center(), Modifiers::none());
        assert_eq!(dismissed.get(), 0);
        let outside = bounds.bottom_right() + point(px(10.0), px(10.0));
        window.simulate_click(outside, Modifiers::none());
        assert_eq!(dismissed.get(), 1);
        window.simulate_keystrokes("escape");
        assert_eq!(dismissed.get(), 2);
    }
}
