use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, AnyElement, App, ClickEvent, Corners, Div, ElementId, FontWeight, Hsla, SharedString,
    Window,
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
use crate::text::hosted::hosted_paragraph::HostedParagraph;
use crate::text::hosted::hosted_text::HostedText;
use crate::text::tracked_text::TrackedText;
use crate::tiles::flying::flying_art::FlyingArt;
use crate::tiles::large::banner_notice::BannerNotice;
use crate::tiles::large::card_words::{acting, CardWords, TITLE_ICON};
use crate::tiles::large::ground::ground;
use crate::tiles::large::large_art::{self, LargeArt};
use crate::tiles::large::large_card_fit::LargeCardFit;
use crate::tiles::tile_art::TileArt;

const SQUARE: f32 = 0.0;
pub(super) const SOURCE: f32 = 11.0;
pub(super) const SOURCE_LINE: f32 = 1.4 * SOURCE;
const SOURCE_OPACITY: f32 = 0.75;
pub(super) const TITLE_LINE: f32 = 0.95;
const TITLE_TRACKING: f32 = -0.045;
const TITLE_ICON_RADIUS: f32 = 0.2;
pub(super) const DESCRIPTION_LINE: f32 = 1.45;
pub(super) const DESCRIPTION_LINES: usize = 2;
const DESCRIPTION_OPACITY: f32 = 0.86;
const NOTES_GAP: f32 = 8.0;
const NOTES_ABOVE: f32 = 2.0;

#[derive(IntoElement)]
pub struct LargeCard {
    id: ElementId,
    fit: LargeCardFit,
    art: TileArt,
    surface: Option<Surface>,
    source: HostedText,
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
            source: HostedText::default(),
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

    pub fn ink(
        art: &TileArt,
        measured: Option<Surface>,
        cx: &App,
    ) -> Hsla {
        hsla(large_art::surface(art, measured, cx).ink())
    }

    pub fn source(
        mut self,
        source: impl Into<HostedText>,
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

    fn name(
        &self,
        ink: Hsla,
    ) -> TrackedText {
        let size = self.fit.title;
        let (line, tracking) = (TITLE_LINE * size, TITLE_TRACKING * size);
        TrackedText::new(self.art.name.clone(), size, line, tracking, ink)
            .weight(FontWeight::SEMIBOLD)
            .family(FontFamily::Display.family())
            .keeping_words()
            .wrap()
    }

    fn words(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let (fit, ink) = (self.fit, Self::ink(&self.art, self.surface, cx));
        let name = self.name(ink).into_any_element();
        let details = self.details.map(IntoElement::into_any_element);
        let acting = acting(&self.id, self.actions, details, fit).keeps_place(
            child_id(&self.id, "actions"),
            window,
            cx,
        );
        let icon = self.icon.map(|icon| {
            icon.size(TITLE_ICON * fit.title)
                .radius(TITLE_ICON_RADIUS * fit.title)
                .into_any_element()
        });
        let description = match self.notice {
            Some(notice) => notice.into_any_element(),
            None => describing(self.description, fit.description, ink).into_any_element(),
        };
        let words = CardWords {
            id: self.id,
            source: naming(self.source, ink).into_any_element(),
            icon,
            name,
            description,
            notes: noting(self.notes),
            acting: acting.into_any_element(),
        };
        words.laid_out(fit)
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
        let ring = match self.art.is_drawn(cx) {
            true => self.art.ink_on_the_picture(cx),
            false => cx.quiver().palette.tint,
        };
        let pressable = Pressable {
            id,
            enabled: true,
            ring: FocusRing::around(ring, 0.0, 0.0),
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
        if self.surface.is_none() {
            self.art.look_at_icon(cx);
        }
        let surface = large_art::surface(&self.art, self.surface, cx);
        let ground = ground(&surface, self.art.is_drawn(cx), fit, SQUARE);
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

pub(super) fn naming(
    source: HostedText,
    ink: Hsla,
) -> HostedParagraph {
    let faded = ink.opacity(SOURCE_OPACITY);
    source.written(|source| {
        TrackedText::new(source, SOURCE, SOURCE_LINE, 0.0, faded)
            .family(FontFamily::Mono.family())
            .breaking_after('/')
            .wrap()
    })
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
