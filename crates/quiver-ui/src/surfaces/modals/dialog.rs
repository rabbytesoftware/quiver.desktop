use gpui::prelude::*;
use gpui::{
    div, px, Animation, AnimationExt, AnyElement, App, ElementId, MouseButton, StyleRefinement,
    Window,
};
use quiver_theme::Radius;

use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::ids::child_id;
use crate::style::parts::part;
use crate::style::style_merge;
use crate::surfaces::modals::close_button::{close_button, in_the_corner};
use crate::surfaces::modals::dismissal::Dismissal;
use crate::surfaces::modals::modal_layer::{popup_focus, ModalLayer, ENTER};
use crate::surfaces::modals::placement::Placement;

const WIDTH: f32 = 512.0;
const INSET: f32 = 16.0;
const TEXT: f32 = 13.0;
const CLOSE_RIGHT: f32 = 16.0;
const CLOSE_TOP: f32 = 12.0;

#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    is_open: bool,
    has_close: bool,
    width: f32,
    dismissal: Dismissal,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            is_open: false,
            has_close: true,
            width: WIDTH,
            dismissal: Dismissal::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn open(
        mut self,
        is_open: bool,
    ) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn width(
        mut self,
        width: f32,
    ) -> Self {
        self.width = width;
        self
    }

    pub fn show_close(
        mut self,
        has_close: bool,
    ) -> Self {
        self.has_close = has_close;
        self
    }

    pub fn on_dismiss(
        mut self,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.dismissal = Dismissal::new(act);
        self
    }
}

impl Styled for Dialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Dialog {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        if !self.is_open {
            return div().into_any_element();
        }
        let palette = cx.quiver().palette;
        let focus = popup_focus(&self.id, window, cx);
        let key = self.id.to_string();
        let room = f32::from(window.viewport_size().width) - 2.0 * INSET;
        let close = self.has_close.then(|| {
            in_the_corner(
                close_button(&self.id, &self.dismissal),
                CLOSE_RIGHT,
                CLOSE_TOP,
            )
        });
        let mut popup = div()
            .id(child_id(&self.id, "popup"))
            .debug_selector(move || key)
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_col()
            .w(px(self.width.min(room)))
            .max_h_full()
            .min_h_0()
            .rounded(px(Radius::CONTROL))
            .bg(palette.solid)
            .text_size(px(TEXT))
            .text_color(palette.foreground)
            .shadow(elevation::dialog(palette.line))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(self.dismissal.on_escape())
            .children(self.children)
            .children(close);
        style_merge::apply(popup.style(), &self.style);
        let entering = popup.with_animation(
            child_id(&self.id, "enter"),
            Animation::new(ENTER),
            |popup, shown| popup.opacity(shown),
        );
        let layer = ModalLayer {
            id: self.id,
            placement: Placement::Dialog,
            inset: INSET,
            popup: entering.into_any_element(),
            dismissal: self.dismissal,
        };
        layer.into_element(window, cx)
    }
}

part!(DialogHeader, |p, d| d
    .flex()
    .flex_col()
    .justify_center()
    .gap(px(8.))
    .min_h(px(53.))
    .pl(px(16.))
    .pr(px(52.))
    .py(px(12.))
    .border_b_1()
    .border_color(p.line));

part!(DialogDescription, |p, d| d
    .text_size(px(13.))
    .line_height(px(19.5))
    .text_color(p.muted_foreground));

part!(DialogPanel, |_p, d| d
    .flex()
    .flex_col()
    .gap(px(8.))
    .p(px(16.)));

part!(DialogFooter, |p, d| d
    .flex()
    .justify_end()
    .gap(px(8.))
    .px(px(16.))
    .py(px(12.))
    .border_t_1()
    .border_color(p.line));
