use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    black, div, px, relative, white, App, ClickEvent, Div, ElementId, FontWeight, SharedString,
    Window,
};
use quiver_theme::Radius;

use crate::badges::badge::Badge;
use crate::inspect::{probe, Kind};
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::ids::child_id;
use crate::style::palette::Palette;
use crate::style::pressable::ClickFn;
use crate::text::tracked_text::TrackedText;
use crate::tiles::tile_action::TileAction;
use crate::tiles::tile_art::TileArt;
use crate::tiles::tile_lift::lifted;
use crate::tiles::tile_strip::{TileStrip, HEIGHT as STRIP};

const CORNER: f32 = 10.0;
const ACTION_HEIGHT: f32 = 24.0;
const ACTION_PADDING: f32 = 9.0;
const ACTION_TEXT: f32 = 11.0;
const CAPTION_TOP: f32 = 9.0;
const CAPTION_TEXT: f32 = 12.0;
const CAPTION_LINE: f32 = 1.35 * CAPTION_TEXT;
const CAPTION_LINES: usize = 2;
const CAPTION_HEIGHT: f32 = 32.0;
const BAR_HEIGHT: f32 = 8.0;
const BAR_PADDING: f32 = 2.0;
const BAR_OPACITY: f32 = 0.46;
const BAR_PACE: Pace = Pace::spring(500);
const LIFTED: &str = "lifted";

#[derive(IntoElement)]
pub struct Tile {
    id: ElementId,
    source: SharedString,
    width: f32,
    art: TileArt,
    strip: Option<TileStrip>,
    badge: Option<Badge>,
    action: Option<TileAction>,
    progress: Option<f32>,
    caption: SharedString,
    on_click: Option<ClickFn>,
    probe: Option<(SharedString, SharedString)>,
}

impl Tile {
    pub fn new(
        id: impl Into<ElementId>,
        source: impl Into<SharedString>,
        width: f32,
        art: TileArt,
    ) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            width,
            art,
            strip: None,
            badge: None,
            action: None,
            progress: None,
            caption: SharedString::default(),
            on_click: None,
            probe: None,
        }
    }

    pub fn strip(
        mut self,
        strip: TileStrip,
    ) -> Self {
        self.strip = Some(strip);
        self
    }

    pub fn badge(
        mut self,
        badge: Option<Badge>,
    ) -> Self {
        self.badge = badge;
        self
    }

    pub fn action(
        mut self,
        action: Option<TileAction>,
    ) -> Self {
        self.action = action;
        self
    }

    pub fn progress(
        mut self,
        fraction: Option<f32>,
    ) -> Self {
        self.progress = fraction;
        self
    }

    pub fn caption(
        mut self,
        caption: impl Into<SharedString>,
    ) -> Self {
        self.caption = caption.into();
        self
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }

    pub fn probe(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        self.probe = Some((id.into(), label.into()));
        self
    }
}

impl RenderOnce for Tile {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let hovered = window.use_keyed_state(child_id(&self.id, "hovered"), cx, |_, _| false);
        let is_hovered = *hovered.read(cx);
        let lift = lifted(child_id(&self.id, "lift"), is_hovered, window, cx);
        let bar = self.progress.map(|fraction| {
            let id = child_id(&self.id, "bar");
            art_bar(glided(id, fraction, BAR_PACE, window, cx))
        });
        let corner = match self.action.filter(|_| is_hovered) {
            Some(action) => Some(action_chip(&self.id, &self.source, action, &palette)),
            None => self
                .badge
                .filter(|_| !is_hovered)
                .map(|badge| in_the_corner().child(badge).into_any_element()),
        };
        let art = div()
            .absolute()
            .left_0()
            .top(px(-lift))
            .size_full()
            .overflow_hidden()
            .child(self.art.naming(is_hovered.then_some(self.source)))
            .children(corner)
            .children(bar);
        let picture = div()
            .relative()
            .w_full()
            .h(px(self.width / 2.0))
            .children(self.strip.filter(|_| lift > 0.0))
            .child(art);
        let state = match lift >= STRIP {
            true => LIFTED,
            false => "",
        };
        let reported = self
            .probe
            .map(|(id, label)| probe(id, Kind::Button, label, true, state));
        let selector = self.id.to_string();
        div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .flex_none()
            .w(px(self.width))
            .on_hover(move |is_hovered, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *is_hovered;
                    cx.notify();
                });
            })
            .when_some(self.on_click, |tile, act| {
                tile.cursor_pointer()
                    .on_click(move |event, window, cx| act(event, window, cx))
            })
            .child(picture)
            .child(caption(self.caption, &palette))
            .children(reported)
    }
}

fn in_the_corner() -> Div {
    div().absolute().right(px(CORNER)).top(px(CORNER))
}

fn action_chip(
    tile: &ElementId,
    source: &SharedString,
    action: TileAction,
    palette: &Palette,
) -> gpui::AnyElement {
    let (label, act) = (action.label, action.on_click);
    let reported = format!("tile.{source}.start");
    let selector = format!("{tile}-action");
    in_the_corner()
        .id(child_id(tile, "action"))
        .debug_selector(move || selector)
        .flex()
        .items_center()
        .h(px(ACTION_HEIGHT))
        .px(px(ACTION_PADDING))
        .rounded(px(Radius::BADGE))
        .bg(palette.card)
        .text_color(palette.foreground)
        .text_size(px(ACTION_TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .shadow(elevation::corner_action())
        .cursor_pointer()
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            act(event, window, cx);
        })
        .child(label.clone())
        .child(probe(reported, Kind::Button, label, true, ""))
        .into_any_element()
}

fn art_bar(fraction: f32) -> impl IntoElement {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(BAR_HEIGHT))
        .p(px(BAR_PADDING))
        .bg(black().opacity(BAR_OPACITY))
        .child(div().h_full().w(relative(fraction)).bg(white()))
}

fn caption(
    text: SharedString,
    palette: &Palette,
) -> impl IntoElement {
    let text = TrackedText::new(
        text,
        CAPTION_TEXT,
        CAPTION_LINE,
        0.0,
        palette.muted_foreground,
    )
    .max_lines(CAPTION_LINES);
    div()
        .mt(px(CAPTION_TOP))
        .min_h(px(CAPTION_HEIGHT))
        .child(text)
}
