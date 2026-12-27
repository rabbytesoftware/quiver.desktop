use gpui::prelude::*;
use gpui::{
    black, div, linear_color_stop, linear_gradient, px, relative, transparent_black, white, App,
    Div, Hsla, Pixels, SharedString, Size, Window,
};
use quiver_theme::{DrawnTone, Mode, Radius, Tint};

use crate::loading::skeleton::Skeleton;
use crate::pictures::arrow_icon::ArrowIcon;
use crate::pictures::dot_pattern::DotPattern;
use crate::pictures::photo::Photo;
use crate::pictures::picture_progress::PictureProgress;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::{hsla, Palette};
use crate::text::tracked_text::TrackedText;
use crate::tiles::art::art_text::{self, OWNER_TEXT, SOURCE_LINE};
use crate::tiles::art::art_tints::ArtTints;
use crate::tiles::art::asked_tint::AskedTint;
use crate::tiles::art::drawn_look::DrawnLook;
use crate::tiles::art::drawn_mark::DrawnMark;
use crate::tiles::art::filling::filling;
use crate::tiles::art::foot_fit::FootFit;

const ANY_WIDTH: f32 = f32::INFINITY;
const PATTERN_OPACITY: f32 = 0.16;
const GHOST_TEXT: f32 = 150.0;
pub(crate) const GHOST_TRACKING: f32 = -0.06;
pub(crate) const GHOST_OPACITY: f32 = 0.1;
const GHOST_RIGHT: f32 = -0.02;
const GHOST_BOTTOM: f32 = -0.18;
const MARGIN: f32 = 14.0;
const MARK_SIDE: f32 = 28.0;
const BESIDE_THE_MARK: f32 = 6.0;
pub(crate) const UNDER_THE_MARK: f32 = MARGIN + MARK_SIDE;
pub(crate) const AFTER_THE_MARK: f32 = MARGIN + MARK_SIDE + BESIDE_THE_MARK;
const MARK: DrawnMark = DrawnMark {
    left: MARGIN,
    top: MARGIN,
    side: MARK_SIDE,
    radius: Radius::BADGE,
    text: 14.0,
    tracking: 0.0,
    opacity: 0.94,
};
const BANNER_TITLE: f32 = 22.0;
const BANNER_GAP: f32 = 5.0;
const BANNER_TOP: f32 = 34.0;
const BANNER_BOTTOM: f32 = 12.0;
const SHADE: f32 = 0.55;
const SHADE_NAMED: f32 = 0.82;
const SHADE_NAMED_FROM: f32 = 0.45;

#[derive(Debug, Clone, PartialEq, IntoElement)]
pub struct TileArt {
    pub(crate) name: SharedString,
    owner: SharedString,
    pub(crate) letter: SharedString,
    hue: f32,
    pub(crate) icon: Option<SharedString>,
    banner: Option<SharedString>,
    source: Option<SharedString>,
    width: f32,
}

impl TileArt {
    pub fn new(
        name: impl Into<SharedString>,
        owner: impl Into<SharedString>,
        letter: impl Into<SharedString>,
        hue: f32,
    ) -> Self {
        Self {
            name: name.into(),
            owner: owner.into(),
            letter: letter.into(),
            hue,
            icon: None,
            banner: None,
            source: None,
            width: ANY_WIDTH,
        }
    }

    pub fn icon(
        mut self,
        url: Option<SharedString>,
    ) -> Self {
        self.icon = url.filter(|url| !url.is_empty());
        self
    }

    pub fn banner(
        mut self,
        url: Option<SharedString>,
    ) -> Self {
        self.banner = url.filter(|url| !url.is_empty());
        self
    }

    pub(crate) fn banner_photo(&self) -> Option<Photo> {
        self.banner.clone().map(Photo::new)
    }

    pub(crate) fn is_drawn(
        &self,
        cx: &mut App,
    ) -> bool {
        self.banner_photo()
            .is_none_or(|banner| !banner.is_loaded(cx))
    }

    pub fn arrow_icon(&self) -> ArrowIcon {
        ArrowIcon::new(self.letter.clone(), self.hue).picture(self.icon.clone())
    }

    pub(crate) fn naming(
        mut self,
        source: Option<SharedString>,
    ) -> Self {
        self.source = source;
        self
    }

    pub(crate) fn fitting(
        mut self,
        width: f32,
    ) -> Self {
        self.width = width;
        self
    }

    fn address(
        &self,
        window: &Window,
    ) -> Option<(TrackedText, f32)> {
        let address = art_text::source(self.source.clone()?);
        let wanted = address.rows_at(self.width - 2.0 * MARGIN, window);
        let rows = FootFit::rows_that_fit(self.width / 2.0, SOURCE_LINE, wanted);
        Some((address.max_lines(rows), SOURCE_LINE * rows as f32))
    }

    fn line(
        &self,
        window: &Window,
    ) -> Option<(TrackedText, f32)> {
        let has_owner = !self.owner.is_empty();
        let owner = has_owner.then(|| (art_text::owner(&self.owner), OWNER_TEXT));
        self.address(window).or(owner)
    }

    fn fit(
        &self,
        window: &Window,
    ) -> FootFit {
        let line = self.line(window).map_or(0.0, |(_, height)| height);
        FootFit::of(self.width / 2.0, line)
    }

    pub(crate) fn tint(
        &self,
        window: &Window,
        cx: &mut App,
    ) -> Tint {
        let asked = AskedTint {
            hue: self.hue,
            icon: self.icon.clone(),
            asker: window.current_view(),
        };
        ArtTints::answer(asked, cx)
    }

    pub(crate) fn look(
        (tint, mode): (Tint, Mode),
        size: Size<Pixels>,
    ) -> DrawnLook {
        DrawnLook {
            ground: ground(tint, mode).into(),
            dots: PATTERN_OPACITY,
            ghost_text: GHOST_TEXT,
            ghost_right: GHOST_RIGHT * f32::from(size.width),
            ghost_bottom: GHOST_BOTTOM * f32::from(size.height),
            mark: MARK,
        }
    }

    fn drawn(
        &self,
        window: &Window,
        cx: &mut App,
    ) -> Div {
        let (tint, mode) = (self.tint(window, cx), cx.quiver().mode);
        let ghost_ink = white().opacity(GHOST_OPACITY);
        let ghost = art_text::letter(self.letter.clone(), GHOST_TEXT, GHOST_TRACKING, ghost_ink);
        let icon = self.icon.clone().map(Photo::new);
        filling()
            .debug_selector(|| "tile-drawn".into())
            .bg(ground(tint, mode))
            .child(DotPattern::Art.in_color(white().opacity(PATTERN_OPACITY)))
            .child(
                div()
                    .absolute()
                    .right(relative(GHOST_RIGHT))
                    .bottom(relative(GHOST_BOTTOM))
                    .child(ghost),
            )
            .children(
                self.fit(window)
                    .has_mark
                    .then(|| MARK.placed((&self.letter, tint), icon)),
            )
    }

    fn foot(
        &self,
        window: &Window,
    ) -> Div {
        let fit = self.fit(window);
        let line = self.line(window).filter(|_| fit.has_line);
        let title = (fit.title > 0.0).then(|| {
            div()
                .debug_selector(|| "tile-drawn-name".into())
                .child(art_text::title(self.name.clone(), fit.title))
        });
        div()
            .debug_selector(|| "tile-drawn-title".into())
            .absolute()
            .left(px(MARGIN))
            .right(px(MARGIN))
            .bottom(px(FootFit::BOTTOM))
            .flex()
            .flex_col()
            .gap(px(fit.gap))
            .children(title)
            .children(line.map(|(line, _)| {
                div()
                    .debug_selector(|| "tile-drawn-line".into())
                    .child(line)
            }))
    }

    fn banner_title(
        &self,
        window: &Window,
    ) -> Div {
        let (shade, from) = match self.source {
            Some(_) => (SHADE_NAMED, SHADE_NAMED_FROM),
            None => (SHADE, 1.0),
        };
        div()
            .debug_selector(|| "tile-banner-title".into())
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .flex()
            .flex_col()
            .gap(px(BANNER_GAP))
            .pt(px(BANNER_TOP))
            .px(px(MARGIN))
            .pb(px(BANNER_BOTTOM))
            .bg(linear_gradient(
                180.0,
                linear_color_stop(transparent_black(), 0.0),
                linear_color_stop(black().opacity(shade), from),
            ))
            .child(art_text::title(self.name.clone(), BANNER_TITLE))
            .children(self.address(window).map(|(address, _)| address))
    }

    fn banner_progress(
        &self,
        cx: &mut App,
    ) -> PictureProgress {
        self.banner_photo()
            .map_or(PictureProgress::Failed, |banner| banner.progress(cx))
    }

    pub(crate) fn named(
        &self,
        window: &Window,
        cx: &mut App,
    ) -> Option<Div> {
        match self.banner_progress(cx) {
            PictureProgress::Loading => None,
            PictureProgress::Shown => Some(self.banner_title(window)),
            PictureProgress::Failed => Some(self.foot(window)),
        }
    }
}

impl RenderOnce for TileArt {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let named = self.named(window, cx);
        let picture = match self.banner_progress(cx) {
            PictureProgress::Failed => self.drawn(window, cx),
            PictureProgress::Loading => awaited(&cx.quiver().palette).children(self.banner_photo()),
            PictureProgress::Shown => filling().children(self.banner_photo()),
        };
        picture.children(named)
    }
}

fn ground(
    tint: Tint,
    mode: Mode,
) -> Hsla {
    hsla(DrawnTone::card(mode).of(tint))
}

fn awaited(palette: &Palette) -> Div {
    let whole = relative(1.0);
    filling()
        .debug_selector(|| "tile-awaited".into())
        .bg(palette.pane)
        .child(Skeleton::new(whole, whole).square())
}
