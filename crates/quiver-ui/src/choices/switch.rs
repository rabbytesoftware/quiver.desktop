use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, white, App, ClickEvent, ElementId, KeyboardButton, Window};

use crate::motion::eased_color::between;
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{Pressable, DISABLED_OPACITY};

const WIDTH: f32 = 34.0;
const HEIGHT: f32 = 20.0;
const THUMB: f32 = 16.0;
const INSET: f32 = 2.0;
const TRAVEL: f32 = 14.0;
const SLIDE: Pace = Pace::spring(200);

type ChangeFn = Box<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    is_on: bool,
    is_disabled: bool,
    on_change: Option<ChangeFn>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            is_on: false,
            is_disabled: false,
            on_change: None,
        }
    }

    pub fn checked(
        mut self,
        is_on: bool,
    ) -> Self {
        self.is_on = is_on;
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
        act: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(act));
        self
    }
}

impl RenderOnce for Switch {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let position = f32::from(u8::from(self.is_on));
        let slide = (self.id.clone(), "slide");
        let shown = glided(slide, position, SLIDE, window, cx);
        let colour = (self.id.clone(), "track");
        let share = glided(colour, position, Pace::TRACK, window, cx);
        let track = between(palette.soft_strong, palette.tint, share);
        let next = !self.is_on;
        let pressable = Pressable {
            id: self.id,
            enabled: !self.is_disabled,
            ring: FocusRing::around(palette.tint, HEIGHT / 2.0, 0.0),
            on_click: self.on_change.map(|change| toggling(change, next)),
        };
        pressable
            .element(window, cx)
            .w(px(WIDTH))
            .h(px(HEIGHT))
            .rounded_full()
            .bg(track)
            .when(self.is_disabled, |track| track.opacity(DISABLED_OPACITY))
            .child(
                div()
                    .absolute()
                    .top(px(INSET))
                    .left(px(INSET + TRAVEL * shown))
                    .size(px(THUMB))
                    .rounded_full()
                    .bg(white())
                    .shadow(elevation::knob()),
            )
    }
}

fn toggling(
    change: ChangeFn,
    next: bool,
) -> crate::style::pressable::ClickFn {
    Rc::new(move |event: &ClickEvent, window, cx| {
        if is_enter(event) {
            return;
        }
        change(next, window, cx);
    })
}

fn is_enter(event: &ClickEvent) -> bool {
    matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter)
}
