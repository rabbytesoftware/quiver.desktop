use gpui::prelude::*;
use gpui::{div, px, white, AnyElement, App, Hsla};
use quiver_theme::NEAR_BLACK;

use super::layout::{gid, row, section};
use crate::style::palette::hsla;
use crate::{
    ActiveQuiver, Badge, BadgeTone, BannerRole, Button, ButtonSize, ButtonTone, GlyphKind, Icon,
    IconButton, IconButtonLook, IconName, ProgressBlock, Tag, TagTone,
};

const ON_BANNER_AROUND: f32 = 10.0;
const SIZES: [(&str, ButtonSize); 4] = [
    ("Small", ButtonSize::Small),
    ("Beside a heading", ButtonSize::BesideAHeading),
    ("Medium", ButtonSize::Medium),
    ("Large", ButtonSize::Large),
];

const ROLES: [(&str, BannerRole); 3] = [
    ("Start", BannerRole::Main),
    ("Update", BannerRole::Other),
    ("Stop", BannerRole::Stop),
];

pub fn page(cx: &App) -> Vec<AnyElement> {
    let palette = cx.quiver().palette;
    vec![
        section(
            "Button",
            vec![
                row("plain", sizes(ButtonTone::Plain), cx),
                row("destructive", sizes(ButtonTone::Destructive), cx),
                row("states", states(), cx),
            ],
            cx,
        ),
        section(
            "On a banner",
            vec![
                banner(white(), palette.block),
                banner(hsla(NEAR_BLACK), hsla(quiver_theme::Color::WHITE)),
            ],
            cx,
        ),
        section(
            "IconButton",
            vec![row("header, sidebar, dialog, card", icon_buttons(), cx)],
            cx,
        ),
        section(
            "Badge and Tag",
            vec![row("badge", badges(), cx), row("tag", tags(cx), cx)],
            cx,
        ),
    ]
}

fn sizes(tone: ButtonTone) -> Vec<AnyElement> {
    let button = |(name, size): (&'static str, ButtonSize)| {
        Button::new(gid(format!("g-{tone:?}-{name}")))
            .tone(tone)
            .size(size)
            .label(name)
            .into_any_element()
    };
    SIZES.map(button).into()
}

fn states() -> Vec<AnyElement> {
    let button = |name: &'static str| Button::new(gid(format!("g-state-{name}"))).label(name);
    vec![
        button("Disabled").disabled(true).into_any_element(),
        button("Loading").loading(true).into_any_element(),
        button("With an icon")
            .child(Icon::new(IconName::Check))
            .into_any_element(),
    ]
}

fn banner(
    ink: Hsla,
    background: Hsla,
) -> AnyElement {
    let buttons = ROLES.map(|(name, role)| {
        Button::new(gid(format!("g-banner-{name}-{ink}")))
            .tone(ButtonTone::Banner(role, ink))
            .size(ButtonSize::Large)
            .label(name)
    });
    let settings = IconButton::new(gid(format!("g-banner-settings-{ink}")), IconName::Gear)
        .look(IconButtonLook::Banner(BannerRole::Other, ink));
    div()
        .flex()
        .gap(px(10.))
        .p(px(20.))
        .bg(background)
        .children(buttons)
        .child(settings)
        .child(ProgressBlock::new("Updating", "2/4 - Verify checksum", 0.36).ink(ink))
        .into_any_element()
}

fn icon_buttons() -> Vec<AnyElement> {
    vec![
        IconButton::new("g-icon-header", IconName::SidebarSimple).into_any_element(),
        IconButton::new("g-icon-mirrored", IconName::SidebarSimple)
            .look(IconButtonLook::Sidebar)
            .mirrored(true)
            .into_any_element(),
        IconButton::new("g-icon-selected", IconName::Gear)
            .selected(true)
            .into_any_element(),
        IconButton::new("g-icon-off", IconName::ArrowRight)
            .disabled(true)
            .into_any_element(),
        IconButton::new("g-icon-dialog", IconName::X)
            .look(IconButtonLook::Dialog)
            .into_any_element(),
        IconButton::new("g-icon-art", IconName::X)
            .look(IconButtonLook::Art(white()))
            .into_any_element(),
        IconButton::new("g-icon-corner", IconName::Pause)
            .look(IconButtonLook::Corner)
            .into_any_element(),
    ]
}

fn badges() -> Vec<AnyElement> {
    vec![
        Badge::new("Installed").into_any_element(),
        Badge::new("Running")
            .glyph("g-badge-running", GlyphKind::Running)
            .into_any_element(),
        Badge::new("Needs attention")
            .tone(BadgeTone::Attention)
            .glyph("g-badge-attention", GlyphKind::NeedsAttention)
            .into_any_element(),
    ]
}

fn tags(cx: &App) -> Vec<AnyElement> {
    vec![
        Tag::new("Auto-made").into_any_element(),
        Tag::new("Connected")
            .tone(TagTone::Positive)
            .into_any_element(),
        Tag::new("Offline")
            .tone(TagTone::Negative)
            .into_any_element(),
        div()
            .p(px(ON_BANNER_AROUND))
            .bg(cx.quiver().palette.block)
            .child(Tag::new("2 unresolved").tone(TagTone::OnBanner))
            .into_any_element(),
    ]
}
