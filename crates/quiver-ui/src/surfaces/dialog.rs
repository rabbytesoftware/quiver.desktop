use gpui::prelude::*;
use gpui::{
    div, px, Animation, AnimationExt, AnyElement, App, ElementId, FontWeight, MouseButton,
    StyleRefinement, Window,
};
use quiver_theme::{FontFamily, Radius};
use std::rc::Rc;

use crate::controls::icon_button::{IconButton, IconButtonLook};
use crate::pictures::icon_name::IconName;
use crate::style::elevation;
use crate::style::ids::child_id;
use crate::style::parts::part;
use crate::style::theme::ActiveQuiver;
use crate::surfaces::overlay::{
    escape_handler, popup_focus, DismissFn, ModalLayer, Placement, ENTER,
};

#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: bool,
    show_close: bool,
    width: f32,
    on_dismiss: Option<DismissFn>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            show_close: true,
            width: 512.0,
            on_dismiss: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn open(
        mut self,
        open: bool,
    ) -> Self {
        self.open = open;
        self
    }

    /// The popup's width in px (`max-w-lg`, 512, by default); narrower windows shrink it to fit.
    /// Pixels, not `w_full().max_w(..)`: a percentage width made the popup's auto height count a
    /// wrapping description as one line, so the footer was squeezed out of the card.
    pub fn width(
        mut self,
        px_width: f32,
    ) -> Self {
        self.width = px_width;
        self
    }

    /// `showCloseButton`.
    pub fn show_close(
        mut self,
        show: bool,
    ) -> Self {
        self.show_close = show;
        self
    }

    /// Called for Escape, a backdrop press and the close button.
    pub fn on_dismiss(
        mut self,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(f));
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

pub(crate) fn close_button(
    id: &ElementId,
    on_dismiss: Option<DismissFn>,
) -> impl IntoElement {
    IconButton::new(child_id(id, "close"), IconName::X)
        .look(IconButtonLook::Dialog)
        .on_click(move |_, window, cx| {
            if let Some(dismiss) = &on_dismiss {
                dismiss(window, cx);
            }
        })
}

impl RenderOnce for Dialog {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }
        let p = cx.quiver().palette;
        let focus = popup_focus(&self.id, window, cx);
        let key = self.id.to_string();
        let mut popup = div()
            .id(child_id(&self.id, "popup"))
            .debug_selector(move || key)
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_col()
            .w(px(self
                .width
                .min(f32::from(window.viewport_size().width) - 32.0)))
            .max_h_full()
            .min_h_0()
            .rounded(px(Radius::CONTROL))
            .bg(p.pane)
            .text_size(px(13.))
            .text_color(p.foreground)
            .shadow(elevation::dialog(p.line))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_key_down(escape_handler(self.on_dismiss.clone()))
            .children(self.children)
            .when(self.show_close, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(16.))
                        .top(px(12.))
                        .child(close_button(&self.id, self.on_dismiss.clone())),
                )
            });
        crate::style::style_merge::apply(popup.style(), &self.style);
        let animated = popup.with_animation(
            child_id(&self.id, "enter"),
            Animation::new(ENTER),
            |el, t| el.opacity(t),
        );
        ModalLayer {
            id: self.id,
            placement: Placement::Dialog,
            inset: 16.0,
            popup: animated.into_any_element(),
            on_dismiss: self.on_dismiss,
        }
        .into_element(window, cx)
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

part!(DialogTitle, |p, d| d
    .font_family(FontFamily::Display.family())
    .text_size(px(20.))
    .line_height(px(24.))
    .font_weight(FontWeight::SEMIBOLD)
    .text_color(p.foreground));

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
