use gpui::prelude::*;
use gpui::{
    black, div, linear_color_stop, linear_gradient, px, relative, transparent_black, white, App,
    Div, Hsla, SharedString, Window,
};
use quiver_theme::{Mode, Oklch, Radius};

use crate::pictures::arrow_icon::ArrowIcon;
use crate::pictures::dot_pattern::DotPattern;
use crate::pictures::photo::Photo;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::hsla;
use crate::tiles::art_text;

const PATTERN_OPACITY: f32 = 0.16;
const GHOST_TEXT: f32 = 150.0;
const GHOST_TRACKING: f32 = -0.06;
const GHOST_OPACITY: f32 = 0.1;
const GHOST_RIGHT: f32 = -0.02;
const GHOST_BOTTOM: f32 = -0.18;
const MARGIN: f32 = 14.0;
const MARK: f32 = 28.0;
const MARK_TEXT: f32 = 14.0;
const MARK_OPACITY: f32 = 0.94;
const FOOT_BOTTOM: f32 = 13.0;
const FOOT_GAP: f32 = 7.0;
const TITLE: f32 = 24.0;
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
    pub(crate) hue: f32,
    pub(crate) icon: Option<SharedString>,
    banner: Option<SharedString>,
    source: Option<SharedString>,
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

    fn background(
        &self,
        mode: Mode,
    ) -> Hsla {
        let (lightness, chroma) = match mode {
            Mode::Light => (0.5, 0.15),
            Mode::Dark => (0.38, 0.11),
        };
        hsla(Oklch::new(lightness, chroma, self.hue).to_color())
    }

    fn mark(&self) -> Div {
        let square = div()
            .absolute()
            .left(px(MARGIN))
            .top(px(MARGIN))
            .size(px(MARK))
            .rounded(px(Radius::BADGE));
        let ink = hsla(Oklch::new(0.45, 0.17, self.hue).to_color());
        let letter = art_text::letter(self.letter.clone(), MARK_TEXT, 0.0, ink);
        let drawn = square
            .bg(white().opacity(MARK_OPACITY))
            .flex()
            .items_center()
            .justify_center()
            .child(letter);
        let Some(url) = self.icon.clone() else {
            return drawn;
        };
        let stand_in = drawn.left_0().top_0();
        div()
            .absolute()
            .left(px(MARGIN))
            .top(px(MARGIN))
            .size(px(MARK))
            .child(Photo::new(url).radius(Radius::BADGE).stand_in(stand_in))
    }

    fn drawn(
        &self,
        mode: Mode,
    ) -> Div {
        let ghost_ink = white().opacity(GHOST_OPACITY);
        let ghost = art_text::letter(self.letter.clone(), GHOST_TEXT, GHOST_TRACKING, ghost_ink);
        let owner = (!self.owner.is_empty()).then(|| art_text::owner(&self.owner));
        let line = self.source.clone().map(art_text::source).or(owner);
        let foot = div()
            .absolute()
            .left(px(MARGIN))
            .right(px(MARGIN))
            .bottom(px(FOOT_BOTTOM))
            .flex()
            .flex_col()
            .gap(px(FOOT_GAP))
            .child(art_text::title(self.name.clone(), TITLE))
            .children(line);
        filling()
            .debug_selector(|| "tile-drawn".into())
            .overflow_hidden()
            .bg(self.background(mode))
            .child(DotPattern::Art.in_color(white().opacity(PATTERN_OPACITY)))
            .child(
                div()
                    .absolute()
                    .right(relative(GHOST_RIGHT))
                    .bottom(relative(GHOST_BOTTOM))
                    .child(ghost),
            )
            .child(self.mark())
            .child(foot)
    }

    fn banner_title(&self) -> impl IntoElement {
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
            .children(self.source.clone().map(art_text::source))
    }
}

impl RenderOnce for TileArt {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let drawn = self.drawn(cx.quiver().mode);
        let Some(banner) = self.banner_photo() else {
            return drawn;
        };
        let title = (!self.is_drawn(cx)).then(|| self.banner_title());
        filling()
            .overflow_hidden()
            .child(banner.stand_in(drawn))
            .children(title)
    }
}

fn filling() -> Div {
    div().absolute().top_0().left_0().size_full()
}
