use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, white, AnyElement, App, ClickEvent, Corners, Div, ElementId, FontWeight, Hsla,
    SharedString, Window,
};
use quiver_theme::art::Surface;
use quiver_theme::FontFamily;

use crate::buttons::round_button::RoundButton;
use crate::inspect::{probe, Kind};
use crate::motion::flights::perch::Perch;
use crate::motion::flights::perched::Perched;
use crate::pictures::arrow_icon::ArrowIcon;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus_ring::FocusRing;
use crate::style::ids::child_id;
use crate::style::palette::hsla;
use crate::style::pressable::{ClickFn, Pressable};
use crate::style::tab_place::keeps_place::KeepsPlace;
use crate::text::tracked_text::TrackedText;
use crate::text::wrapped_text::wrapping_box;
use crate::tiles::flying::flying_art::FlyingArt;
use crate::tiles::large::banner_notice::BannerNotice;
use crate::tiles::large::ground::ground;
use crate::tiles::large::large_art::{own_color, LargeArt};
use crate::tiles::large::large_card_fit::LargeCardFit;
use crate::tiles::tile_art::TileArt;

const SQUARE: f32 = 0.0;
const SOURCE: f32 = 11.0;
pub(super) const SOURCE_LINE: f32 = 1.4 * SOURCE;
const SOURCE_OPACITY: f32 = 0.75;
pub(super) const TITLE_LINE: f32 = 0.95;
const TITLE_TRACKING: f32 = -0.045;
const TITLE_ICON: f32 = 1.05;
const TITLE_ICON_RADIUS: f32 = 0.2;
const TITLE_ICON_GAP: f32 = 0.3;
const TITLE_ICON_BELOW: f32 = 0.06;
pub(super) const DESCRIPTION_LINE: f32 = 1.45;
pub(super) const DESCRIPTION_LINES: usize = 2;
const DESCRIPTION_WIDTH: f32 = 400.0;
const DESCRIPTION_OPACITY: f32 = 0.86;
const ACTIONS_GAP: f32 = 10.0;
pub(super) const ACTIONS_ABOVE: f32 = 14.0;
const DETAILS_BEFORE: f32 = 6.0;
const NOTES_GAP: f32 = 8.0;
const NOTES_ABOVE: f32 = 2.0;

#[derive(IntoElement)]
pub struct LargeCard {
    id: ElementId,
    fit: LargeCardFit,
    art: TileArt,
    surface: Option<Surface>,
    source: SharedString,
    icon: Option<ArrowIcon>,
    description: SharedString,
    notice: Option<BannerNotice>,
    notes: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    details: Option<RoundButton>,
    on_banner: Option<ClickFn>,
    perch: Option<Perch>,
}

impl LargeCard {
    pub fn new(
        id: impl Into<ElementId>,
        fit: LargeCardFit,
        art: TileArt,
        surface: Option<Surface>,
    ) -> Self {
        Self {
            id: id.into(),
            fit,
            art,
            surface,
            source: SharedString::default(),
            icon: None,
            description: SharedString::default(),
            notice: None,
            notes: Vec::new(),
            actions: Vec::new(),
            details: None,
            on_banner: None,
            perch: None,
        }
    }

    pub fn ink(surface: Option<&Surface>) -> Hsla {
        surface.map_or_else(white, |surface| hsla(surface.ink()))
    }

    pub fn source(
        mut self,
        source: impl Into<SharedString>,
    ) -> Self {
        self.source = source.into();
        self
    }

    pub fn icon(
        mut self,
        icon: ArrowIcon,
    ) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn description(
        mut self,
        description: impl Into<SharedString>,
    ) -> Self {
        self.description = description.into();
        self
    }

    pub fn notice(
        mut self,
        notice: Option<BannerNotice>,
    ) -> Self {
        self.notice = notice;
        self
    }

    pub fn note(
        mut self,
        note: impl IntoElement,
    ) -> Self {
        self.notes.push(note.into_any_element());
        self
    }

    pub fn details(
        mut self,
        button: RoundButton,
    ) -> Self {
        self.details = Some(button.on_picture(self.surface.is_some()));
        self
    }

    pub fn perch(
        mut self,
        perch: Perch,
    ) -> Self {
        self.perch = Some(perch);
        self
    }

    pub fn on_banner(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_banner = Some(Rc::new(act));
        self
    }

    fn title(
        &self,
        ink: Hsla,
    ) -> Div {
        let size = self.fit.title;
        let (line, tracking) = (TITLE_LINE * size, TITLE_TRACKING * size);
        let name = TrackedText::new(self.art.name.clone(), size, line, tracking, ink)
            .weight(FontWeight::SEMIBOLD)
            .family(FontFamily::Display.family())
            .keeping_words()
            .wrap();
        let icon = self.icon.clone().map(|icon| {
            icon.size(TITLE_ICON * size)
                .radius(TITLE_ICON_RADIUS * size)
        });
        div()
            .flex()
            .items_center()
            .gap(px(TITLE_ICON_GAP * size))
            .when(icon.is_some(), |row| row.pb(px(TITLE_ICON_BELOW * size)))
            .children(icon)
            .child(marked(&self.id, "name").flex_1().child(name))
    }

    fn words(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let (fit, ink) = (self.fit, Self::ink(self.surface.as_ref()));
        let title = self.title(ink);
        let id = self.id.clone();
        let selector = format!("{id}.actions");
        let gap = px(fit.gap);
        let notes = noting(self.notes).map(|notes| notes.mt(gap));
        let acting = acting(self.actions, self.details, fit.gap)
            .debug_selector(move || selector)
            .keeps_place(child_id(&self.id, "actions"), window, cx);
        let description = match self.notice {
            Some(notice) => notice.into_any_element(),
            None => describing(self.description, fit.description, ink).into_any_element(),
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .when(fit.is_stacked, |words| words.w(px(fit.banner_width)))
            .px(px(fit.padding_x))
            .py(px(fit.padding_y))
            .child(
                marked(&id, "source")
                    .mb_auto()
                    .child(naming(self.source, ink)),
            )
            .child(title.mt(gap))
            .child(
                marked(&id, "description")
                    .mt(gap)
                    .max_w(px(DESCRIPTION_WIDTH))
                    .child(description),
            )
            .children(notes)
            .child(acting)
            .child(div().h(gap).mt_auto())
    }

    fn still(
        &self,
        art: AnyElement,
    ) -> Div {
        let place = format!("{}.banner", self.id);
        let selector = place.clone();
        div()
            .debug_selector(move || selector)
            .relative()
            .flex_none()
            .w(px(self.fit.banner_width))
            .h(px(self.fit.banner_height()))
            .child(art)
            .child(probe(place, Kind::Other, self.art.name.clone(), true, ""))
    }

    fn banner(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (width, height) = (self.fit.banner_width, self.fit.banner_height());
        let flying = self.art.clone();
        let in_flight =
            move |looks, share, size| FlyingArt::new(flying.clone(), looks, share, size);
        let art = LargeArt {
            art: self.art.clone(),
            corners: Corners::default(),
        };
        let art = Perched::new(art, self.perch.clone(), in_flight).into_any_element();
        let Some(act) = self.on_banner.clone() else {
            return self.still(art).into_any_element();
        };
        let id = child_id(&self.id, "banner");
        let name = self.art.name.clone();
        let reported = probe(format!("{}.banner", self.id), Kind::Button, name, true, "");
        let pressable = Pressable {
            id,
            enabled: true,
            ring: FocusRing::around(cx.quiver().palette.tint, 0.0, 0.0),
            on_click: Some(act),
        };
        let (banner, ring) = pressable.apart(window, cx);
        let selector = format!("{}.banner", self.id);
        banner
            .debug_selector(move || selector)
            .w(px(width))
            .h(px(height))
            .child(art)
            .children(ring)
            .child(reported)
            .into_any_element()
    }
}

impl ParentElement for LargeCard {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.actions.extend(elements);
    }
}

impl RenderOnce for LargeCard {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (selector, fit) = (self.id.to_string(), self.fit);
        let banner = self.banner(window, cx);
        let is_drawn = self.art.is_drawn(cx);
        let ground = ground(
            self.surface.as_ref(),
            is_drawn,
            fit,
            SQUARE,
            own_color(&self.art, cx.quiver().drawn),
        );
        let card = div()
            .id(self.id.clone())
            .debug_selector(move || selector)
            .relative()
            .flex()
            .w_full()
            .child(ground);
        let words = self.words(window, cx);
        if fit.is_stacked {
            return card.flex_col().child(banner).child(words);
        }
        card.child(words)
            .child(div().flex().flex_none().items_center().child(banner))
    }
}

fn marked(
    id: &ElementId,
    part: &'static str,
) -> Div {
    let selector = format!("{id}.{part}");
    wrapping_box().debug_selector(move || selector)
}

pub(super) fn naming(
    source: SharedString,
    ink: Hsla,
) -> TrackedText {
    let faded = ink.opacity(SOURCE_OPACITY);
    TrackedText::new(source, SOURCE, SOURCE_LINE, 0.0, faded)
        .family(FontFamily::Mono.family())
        .breaking_after('/')
        .wrap()
}

fn describing(
    description: SharedString,
    size: f32,
    ink: Hsla,
) -> TrackedText {
    let faded = ink.opacity(DESCRIPTION_OPACITY);
    let line = DESCRIPTION_LINE * size;
    TrackedText::new(description, size, line, 0.0, faded).max_lines(DESCRIPTION_LINES)
}

fn noting(notes: Vec<AnyElement>) -> Option<Div> {
    if notes.is_empty() {
        return None;
    }
    let row = div()
        .flex()
        .flex_wrap()
        .gap(px(NOTES_GAP))
        .pt(px(NOTES_ABOVE))
        .children(notes);
    Some(row)
}

fn acting(
    actions: Vec<AnyElement>,
    details: Option<RoundButton>,
    gap: f32,
) -> Div {
    let mut actions = actions.into_iter();
    let first = actions
        .next()
        .map(|action| div().flex().min_w_0().child(action));
    let others = actions.map(|action| div().flex_none().child(action));
    let details = details.map(|button| div().flex_none().ml(px(DETAILS_BEFORE)).child(button));
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(ACTIONS_GAP))
        .mt_auto()
        .pt(px(ACTIONS_ABOVE + gap))
        .children(first)
        .children(others)
        .children(details)
}
