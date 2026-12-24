use gpui::prelude::*;
use gpui::{div, px, App, SharedString, Window};
use quiver_theme::FontFamily;

use crate::pictures::arrow_icon::ArrowIcon;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::Palette;
use crate::tiles::level::Level;
use crate::tiles::level_meter::LevelMeter;
use crate::tiles::parent_badge::ParentBadge;
use crate::tiles::system::System;

pub(crate) const HEIGHT: f32 = 30.0;
const PADDING: f32 = 10.0;
const GAP: f32 = 8.0;
const TEXT: f32 = 10.0;
const PICTURE: f32 = 16.0;
const SYMBOL: f32 = 12.0;
const FEATHER_OPACITY: f32 = 0.6;
const SYSTEM_GAP: f32 = 6.0;
const STAR_GAP: f32 = 4.0;
const PARENT_MARGIN: f32 = 2.0;

#[derive(IntoElement)]
pub struct TileStrip {
    icon: ArrowIcon,
    version: SharedString,
    level: Option<Level>,
    parent: Option<ParentBadge>,
    systems: Vec<System>,
    own_system: Option<System>,
    stars: Option<SharedString>,
}

impl TileStrip {
    pub fn new(
        icon: ArrowIcon,
        version: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon: icon.size(PICTURE),
            version: version.into(),
            level: None,
            parent: None,
            systems: Vec::new(),
            own_system: None,
            stars: None,
        }
    }

    pub fn auto_made(
        mut self,
        level: Option<Level>,
    ) -> Self {
        self.level = level;
        self
    }

    pub fn parent(
        mut self,
        parent: Option<ParentBadge>,
    ) -> Self {
        self.parent = parent;
        self
    }

    pub fn systems(
        mut self,
        systems: Vec<System>,
        own: Option<System>,
    ) -> Self {
        self.systems = systems;
        self.own_system = own;
        self
    }

    pub fn stars(
        mut self,
        stars: Option<SharedString>,
    ) -> Self {
        self.stars = stars;
        self
    }

    fn system_icons(
        &self,
        palette: &Palette,
    ) -> impl IntoElement {
        let (own, tint) = (self.own_system, palette.tint);
        let icons = self.systems.iter().map(move |system| {
            let icon = system.icon(SYMBOL);
            if Some(*system) == own {
                return icon.color(tint);
            }
            icon
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(SYSTEM_GAP))
            .children(icons)
    }
}

impl RenderOnce for TileStrip {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let systems = self.parent.is_none().then(|| self.system_icons(&palette));
        let made = self.level.map(|level| {
            let feather = Icon::new(IconName::Feather).size(SYMBOL);
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(GAP))
                .child(div().opacity(FEATHER_OPACITY).child(feather))
                .child(LevelMeter::small(level))
        });
        let parent = self
            .parent
            .map(|parent| div().min_w_0().mr(px(PARENT_MARGIN)).child(parent));
        let stars = self.stars.map(|count| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(STAR_GAP))
                .child(count)
                .child(Icon::new(IconName::Star).size(SYMBOL))
        });
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(HEIGHT))
            .px(px(PADDING))
            .flex()
            .items_center()
            .gap(px(GAP))
            .bg(palette.card)
            .text_color(palette.foreground)
            .font_family(FontFamily::Mono.family())
            .text_size(px(TEXT))
            .line_height(px(TEXT))
            .child(self.icon)
            .child(div().flex_none().child(self.version))
            .children(made)
            .child(div().flex_1())
            .children(parent)
            .children(systems)
            .children(stars)
    }
}
