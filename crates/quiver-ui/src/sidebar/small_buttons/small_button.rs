use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ElementId, FontWeight, Keystroke, MouseButton, SharedString, Window};

use crate::inspect::{probe, Kind};
use crate::keyboard::drawn_controls::control_drawn;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::sidebar::small_buttons::small_button_look::SmallButtonLook;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::keyed_focus;
use crate::style::focus_ring::FocusRing;

const HEIGHT: f32 = 24.0;
const PADDING: f32 = 8.0;
const RADIUS: f32 = 7.0;
const GAP: f32 = 5.0;
const ICON: f32 = 12.0;
const PRESSING_KEYS: [&str; 2] = ["enter", "space"];

type PressFn = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SmallButton {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    look: SmallButtonLook,
    is_still: bool,
    on_press: PressFn,
}

impl SmallButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on_press: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            look: SmallButtonLook::default(),
            is_still: false,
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

    pub fn still(
        mut self,
        is_still: bool,
    ) -> Self {
        self.is_still = is_still;
        self
    }
}

impl RenderOnce for SmallButton {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let paint = self.look.paint(&palette);
        let focus = keyed_focus(&self.id, window, cx);
        if !self.is_still {
            control_drawn(&focus, window, cx);
        }
        let ring = focus
            .is_focused(window)
            .then(|| FocusRing::around(palette.tint, RADIUS, 0.0).element());
        let selector = self.id.to_string();
        let reported = probe(selector.clone(), Kind::Button, self.label.clone(), true, "");
        let (press, press_by_key) = (self.on_press.clone(), self.on_press);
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
            .when(!self.is_still, |button| {
                button.track_focus(&focus).tab_stop(true)
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                window.prevent_default();
                press(window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if !is_a_press(&event.keystroke) {
                    return;
                }
                cx.stop_propagation();
                press_by_key(window, cx);
            })
            .children(self.icon.map(|icon| Icon::new(icon).size(ICON)))
            .child(self.label)
            .children(ring)
            .child(reported)
    }
}

fn is_a_press(key: &Keystroke) -> bool {
    !key.modifiers.modified() && PRESSING_KEYS.contains(&key.key.as_str())
}
