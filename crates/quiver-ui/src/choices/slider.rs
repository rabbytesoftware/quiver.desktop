use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Div, ElementId, MouseButton, Pixels, Stateful, StyleRefinement, Window};

use crate::choices::slider_drag::SliderDrag;
use crate::choices::slider_scale::{travel, SliderScale, THUMB_WIDTH};
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::focus::{keyed_focus, FocusableExt};
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::style_merge;
use crate::surfaces::edge::Edge;

const HEIGHT: f32 = 16.0;
const TRACK_HEIGHT: f32 = 6.0;
const TRACK_OPACITY: f32 = 0.3;
const THUMB: &str = "thumb";
const BORDER: f32 = 1.0;
const RING_WIDTH: f32 = 4.0;
const RING_OPACITY: f32 = 0.5;
const DISABLED_OPACITY: f32 = 0.5;

pub(crate) type ChangeFn = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    scale: SliderScale,
    is_disabled: bool,
    on_change: Option<ChangeFn>,
    style: StyleRefinement,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.0,
            scale: SliderScale::default(),
            is_disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn value(
        mut self,
        value: f32,
    ) -> Self {
        self.value = value;
        self
    }

    pub fn range(
        mut self,
        min: f32,
        max: f32,
    ) -> Self {
        self.scale = SliderScale {
            min,
            max,
            ..self.scale
        };
        self
    }

    pub fn step(
        mut self,
        step: f32,
    ) -> Self {
        self.scale.step = step;
        self
    }

    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn on_change(
        mut self,
        act: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(act));
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Slider {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let focus = keyed_focus(&self.id, window, cx);
        let drag =
            window.use_keyed_state(child_id(&self.id, "drag"), cx, |_, _| SliderDrag::default());
        let along = self.scale.fraction(self.value) * travel(drag.read(cx).track);
        let (scale, value, key) = (self.scale, self.value, self.id.to_string());
        let report = self.on_change.unwrap_or_else(|| Rc::new(|_, _, _| {}));
        let mut slider = div()
            .id(self.id)
            .debug_selector(move || key)
            .relative()
            .w_full()
            .h(px(HEIGHT))
            .flex()
            .items_center()
            .child(SliderDrag::follow(&drag, scale, report.clone()))
            .child(track(px(along + THUMB_WIDTH / 2.0), &palette));
        style_merge::apply(slider.style(), &self.style);
        let thumb = thumb(px(along), &palette);
        if self.is_disabled {
            return slider.opacity(DISABLED_OPACITY).child(thumb);
        }
        let report_key = report.clone();
        let ring = match focus.is_focused(window) {
            true => ring(&palette).into_any_element(),
            false => on_hover(ring(&palette)).into_any_element(),
        };
        let thumb = thumb
            .group(THUMB)
            .tab_stop(true)
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                let Some(next) = scale.after_key(&event.keystroke.key, value) else {
                    return;
                };
                report_key(next, window, cx);
                cx.stop_propagation();
            })
            .child(ring);
        slider
            .cursor_pointer()
            .no_pointer_focus()
            .on_mouse_down(MouseButton::Left, SliderDrag::start(drag, scale, report))
            .child(thumb)
    }
}

fn track(
    filled: Pixels,
    palette: &Palette,
) -> Div {
    div()
        .w_full()
        .h(px(TRACK_HEIGHT))
        .overflow_hidden()
        .bg(palette.muted_foreground.opacity(TRACK_OPACITY))
        .child(div().h_full().w(filled).bg(palette.foreground))
}

fn thumb(
    left: Pixels,
    palette: &Palette,
) -> Stateful<Div> {
    div()
        .id(THUMB)
        .absolute()
        .top_0()
        .left(left)
        .w(px(THUMB_WIDTH))
        .h(px(HEIGHT))
        .border(px(BORDER))
        .border_color(palette.foreground)
        .bg(palette.foreground)
        .shadow(elevation::knob())
}

fn ring(palette: &Palette) -> Edge {
    Edge::around(palette.foreground.opacity(RING_OPACITY), 0.0)
        .width(RING_WIDTH)
        .outside_a_border(BORDER)
}

fn on_hover(ring: Edge) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .invisible()
        .group_hover(THUMB, Styled::visible)
        .child(ring)
}
