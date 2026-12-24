use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, App, ElementId, FontWeight, MouseButton, MouseDownEvent, SharedString, Window,
};

use crate::inspect::{probe, Kind};
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::small_buttons::small_button_look::SmallButtonLook;
use crate::style::active_quiver::ActiveQuiver;

const HEIGHT: f32 = 24.0;
const PADDING: f32 = 8.0;
const RADIUS: f32 = 7.0;
const GAP: f32 = 5.0;
const ICON: f32 = 12.0;

type PressFn = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SmallButton {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    look: SmallButtonLook,
    on_press: PressFn,
}

impl SmallButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            look: SmallButtonLook::default(),
            on_press: Rc::new(on_press),
        }
    }

    pub fn icon(
        mut self,
        icon: IconName,
    ) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn look(
        mut self,
        look: SmallButtonLook,
    ) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SmallButton {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let paint = self.look.paint(&cx.quiver().palette);
        let selector = self.id.to_string();
        let reported = probe(selector.clone(), Kind::Button, self.label.clone(), true, "");
        let press = self.on_press;
        div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(RADIUS))
            .text_size(px(paint.text))
            .font_weight(FontWeight(paint.weight))
            .text_color(paint.ink)
            .whitespace_nowrap()
            .cursor_pointer()
            .when_some(paint.fill, |button, fill| button.bg(fill))
            .hover(move |style| style.bg(paint.hover))
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                cx.stop_propagation();
                press(event, window, cx);
            })
            .children(self.icon.map(|icon| Icon::new(icon).size(ICON)))
            .child(self.label)
            .child(reported)
    }
}
