use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    black, div, px, relative, white, AnyElement, App, ClickEvent, Div, ElementId, Interactivity,
    SharedString, Stateful, StatefulInteractiveElement, Window,
};
use quiver_theme::Radius;

use crate::badges::badge::Badge;
use crate::inspect::{probe, Kind};
use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::presses::{clicked, forget_a_press_on};
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::{keyed_focus, FocusableExt};
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::pressable::ClickFn;
use crate::style::reveal::revealed;
use crate::style::tab_place::keeps_place::KeepsPlace;
use crate::style::tab_place::keyboard_holder::note_the_holder;
use crate::tiles::caption_words::CaptionWords;
use crate::tiles::tile_action::TileAction;
use crate::tiles::tile_art::TileArt;
use crate::tiles::tile_caption::TileCaption;
use crate::tiles::tile_lift::lifted;
use crate::tiles::tile_strip::{TileStrip, HEIGHT as STRIP};

const CORNER: f32 = 10.0;
const ACTIONS_GAP: f32 = 4.0;
const BAR_HEIGHT: f32 = 8.0;
const BAR_PADDING: f32 = 2.0;
const BAR_OPACITY: f32 = 0.46;
const BAR_PACE: Pace = Pace::spring(500);
const DRAGGED: f32 = 0.35;
const LIFTED: &str = "lifted";

#[derive(IntoElement)]
pub struct Tile {
    id: ElementId,
    base: Stateful<Div>,
    source: SharedString,
    width: f32,
    art: TileArt,
    strip: Option<TileStrip>,
    badge: Option<Badge>,
    actions: Vec<TileAction>,
    progress: Option<f32>,
    caption: CaptionWords,
    is_dragged: bool,
    probe: Option<(SharedString, SharedString)>,
    on_click: Option<ClickFn>,
}

impl Tile {
    pub fn new(
        id: impl Into<ElementId>,
        source: impl Into<SharedString>,
        width: f32,
        art: TileArt,
    ) -> Self {
        let id = id.into();
        let selector = id.to_string();
        Self {
            base: div().id(id.clone()).debug_selector(move || selector),
            id,
            source: source.into(),
            width,
            art,
            strip: None,
            badge: None,
            actions: Vec::new(),
            progress: None,
            caption: CaptionWords::default(),
            is_dragged: false,
            probe: None,
            on_click: None,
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

    pub fn actions(
        mut self,
        actions: impl IntoIterator<Item = TileAction>,
    ) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    pub fn progress(
        mut self,
        fraction: Option<f32>,
    ) -> Self {
        self.progress = fraction;
        self
    }

    pub fn heading(
        mut self,
        heading: Option<SharedString>,
    ) -> Self {
        self.caption.heading = heading;
        self
    }

    pub fn caption(
        mut self,
        caption: impl Into<SharedString>,
    ) -> Self {
        self.caption.text = caption.into();
        self
    }

    pub fn caption_whole_in_a_tooltip(
        mut self,
        is_whole: bool,
    ) -> Self {
        self.caption.is_whole_in_a_tooltip = is_whole;
        self
    }

    pub fn dragged(
        mut self,
        is_dragged: bool,
    ) -> Self {
        self.is_dragged = is_dragged;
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

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }

    pub fn height(
        width: f32,
        has_heading: bool,
    ) -> f32 {
        width / 2.0 + TileCaption::height(has_heading)
    }

    fn corner(
        badge: Option<Badge>,
        actions: Vec<TileAction>,
        is_raised: bool,
    ) -> Option<Div> {
        let corner = div()
            .absolute()
            .right(px(CORNER))
            .top(px(CORNER))
            .flex()
            .gap(px(ACTIONS_GAP));
        if is_raised {
            return (!actions.is_empty()).then(|| corner.children(actions));
        }
        badge.map(|badge| corner.child(badge))
    }
}

impl InteractiveElement for Tile {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for Tile {}

impl ParentElement for Tile {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.base.extend(elements);
    }
}

impl RenderOnce for Tile {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let focus = keyed_focus(&self.id, window, cx);
        note_the_holder(&self.id, &focus, window, cx);
        if !focus.is_focused(window) {
            forget_a_press_on(&focus, cx);
        }
        let hovered = window.use_keyed_state(child_id(&self.id, "hovered"), cx, |_, _| false);
        let is_raised = *hovered.read(cx) || focus.contains_focused(window, cx);
        let lift = lifted(child_id(&self.id, "lift"), is_raised, window, cx);
        let bar = self.progress.map(|fraction| {
            let id = child_id(&self.id, "bar");
            art_bar(glided(id, fraction, BAR_PACE, window, cx))
        });
        let ring = focus.is_focused(window).then(|| {
            let ring = FocusRing::around(palette.tint, Radius::BADGE, 0.0);
            ring.element().child(revealed(&self.id, window, cx))
        });
        let art = div()
            .keeps_place(child_id(&self.id, "actions"), window, cx)
            .absolute()
            .left_0()
            .top(px(-lift))
            .size_full()
            .overflow_hidden()
            .child(self.art.naming(is_raised.then_some(self.source)))
            .children(Self::corner(self.badge, self.actions, is_raised))
            .children(bar);
        let picture = div()
            .relative()
            .w_full()
            .h(px(self.width / 2.0))
            .bg(palette.soft)
            .children(self.strip.filter(|_| lift > 0.0))
            .child(art);
        let state = match lift >= STRIP {
            true => LIFTED,
            false => "",
        };
        let reported = self
            .probe
            .map(|(id, label)| probe(id, Kind::Button, label, true, state));
        let caption = TileCaption {
            id: child_id(&self.id, "caption"),
            width: self.width,
            words: self.caption,
        };
        self.base
            .relative()
            .flex_none()
            .w(px(self.width))
            .cursor_pointer()
            .track_focus(&focus)
            .tab_stop(true)
            .no_pointer_focus()
            .when_some(self.on_click, |tile, act| clicked(tile, &focus, act))
            .on_hover(move |is_hovered, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *is_hovered;
                    cx.notify();
                });
            })
            .when(self.is_dragged, |tile| tile.opacity(DRAGGED))
            .child(picture)
            .child(caption)
            .children(ring)
            .children(reported)
    }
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
