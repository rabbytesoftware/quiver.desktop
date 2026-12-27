use gpui::prelude::*;
use gpui::{div, px, App, Div, SharedString, Window};
use quiver_theme::FontFamily;

use crate::pictures::arrow_icon::ArrowIcon;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::Palette;
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::tiles::level::Level;
use crate::tiles::level_meter::LevelMeter;
use crate::tiles::parent_badge::ParentBadge;
use crate::tiles::system::System;

pub(crate) const HEIGHT: f32 = 30.0;
const PADDING: f32 = 10.0;
const GAP: f32 = 8.0;
const GAP_BESIDE_PARENT: f32 = 6.0;
const TEXT: f32 = 10.0;
const PICTURE: f32 = 16.0;
const SYMBOL: f32 = 12.0;
const FEATHER: &str = "feather";
const FEATHER_OPACITY: f32 = 0.6;
const SYSTEM_GAP: f32 = 6.0;
const STAR_GAP: f32 = 4.0;
const PARENT_MARGIN: f32 = 2.0;

#[derive(IntoElement)]
pub struct TileStrip {
    icon: ArrowIcon,
    version: SharedString,
    auto_made: Option<(Option<Level>, SharedString)>,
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
            auto_made: None,
            parent: None,
            systems: Vec::new(),
            own_system: None,
            stars: None,
        }
    }

    pub fn auto_made(
        mut self,
        level: Option<Level>,
        tip: impl Into<SharedString>,
    ) -> Self {
        self.auto_made = Some((level, tip.into()));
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
            let icon = match Some(*system) == own {
                true => system.icon(SYMBOL).color(tint),
                false => system.icon(SYMBOL),
            };
            let name = system.name();
            div().id(name).relative().child(icon).tip(tooltip(name))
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
        let gap = match self.parent.is_some() {
            true => GAP_BESIDE_PARENT,
            false => GAP,
        };
        let made = self.auto_made.map(|(level, tip)| made(level, tip, gap));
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
            .gap(px(gap))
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

fn made(
    level: Option<Level>,
    tip: SharedString,
    gap: f32,
) -> Div {
    let feather = div()
        .id(FEATHER)
        .debug_selector(|| FEATHER.into())
        .relative()
        .opacity(FEATHER_OPACITY)
        .child(Icon::new(IconName::Feather).size(SYMBOL))
        .tip(tooltip(tip));
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(gap))
        .child(feather)
        .children(level.map(LevelMeter::small))
}
