use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, ClickEvent, ElementId, FontWeight, SharedString, Window};
use quiver_theme::{FontFamily, Radius};

use crate::inspect::{probe, Kind};
use crate::motion::pace::Pace;
use crate::motion::pointer_glide::PointerGlide;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::pressable::{ClickFn, Pressable};
use crate::text::tracked_text::TrackedText;

const HEIGHT: f32 = 24.0;
const GAP: f32 = 6.0;
const TEXT: f32 = 11.0;
const TRACKING: f32 = 0.06 * TEXT;
const ARROW: f32 = 12.0;
const WORDS_OPACITY: f32 = 0.7;
const NAME_WIDTH: f32 = 340.0;

#[derive(IntoElement)]
pub struct BackLink {
    id: ElementId,
    words: SharedString,
    picture: AnyElement,
    name: SharedString,
    on_click: ClickFn,
}

impl BackLink {
    pub const ARROW_ICON: f32 = 14.0;
    pub const PAGE_ICON: f32 = ARROW;

    pub fn new(
        id: impl Into<ElementId>,
        words: impl Into<SharedString>,
        picture: impl IntoElement,
        name: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            words: words.into(),
            picture: picture.into_any_element(),
            name: name.into(),
            on_click: Rc::new(on_click),
        }
    }
}

impl RenderOnce for BackLink {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let over = PointerGlide::over(&self.id, Pace::CONTROL_HOVER, window, cx);
        let ink = over.color(palette.muted_foreground, palette.foreground);
        let spoken = format!("{} {}", self.words, self.name);
        let reported = probe(self.id.to_string(), Kind::Button, spoken, true, "");
        let pressable = Pressable {
            id: self.id,
            enabled: true,
            ring: FocusRing::around(palette.tint, Radius::BADGE, 0.0),
            on_click: Some(self.on_click),
        };
        let words = capitals(&self.words);
        let name = capitals(&self.name);
        let link = pressable
            .element(window, cx)
            .flex()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .text_color(ink)
            .child(over.watcher())
            .child(Icon::new(IconName::ArrowLeft).size(px(ARROW)))
            .child(div().flex_none().opacity(WORDS_OPACITY).child(words))
            .child(self.picture)
            .child(
                div()
                    .max_w(px(NAME_WIDTH))
                    .min_w_0()
                    .text_color(palette.foreground)
                    .child(name),
            )
            .child(reported);
        div().flex().child(link)
    }
}

fn capitals(text: &SharedString) -> TrackedText {
    TrackedText::inherit_color(text.to_uppercase(), TEXT, TEXT, TRACKING)
        .weight(FontWeight::MEDIUM)
        .family(FontFamily::Mono.family())
}
