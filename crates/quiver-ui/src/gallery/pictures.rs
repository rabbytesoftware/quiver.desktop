use gpui::prelude::*;
use gpui::{AnyElement, App};

use super::layout::{gid, row, section};
use crate::{ArrowIcon, Avatar, FlickerSpinner, GlyphKind, Icon, IconName, StatusGlyph};

const ICONS_IN_A_ROW: usize = 20;
const ICON_SIZES: [f32; 2] = [14.0, 24.0];
const ARROW_ICON_SIZES: [f32; 6] = [12.0, 14.0, 16.0, 18.0, 20.0, 44.0];

const GLYPHS: [GlyphKind; 6] = [
    GlyphKind::Running,
    GlyphKind::NeedsAttention,
    GlyphKind::UpdateAvailable,
    GlyphKind::Busy,
    GlyphKind::Downloading,
    GlyphKind::DownloadAtRest,
];

pub fn page(cx: &App) -> Vec<AnyElement> {
    let spinners = [16.0, 24.0, 48.0].map(|size| {
        FlickerSpinner::new(gid(format!("g-spinner-{size}")))
            .size(size)
            .into_any_element()
    });
    let glyphs = GLYPHS
        .map(|kind| StatusGlyph::new(gid(format!("g-glyph-{kind:?}")), kind).into_any_element());
    let arrows =
        ARROW_ICON_SIZES.map(|size| ArrowIcon::new("D", 255.0).size(size).into_any_element());
    let icons = ICON_SIZES.into_iter().flat_map(|size| icon_rows(size, cx));
    vec![
        section("Icon", icons.collect(), cx),
        section(
            "Spinner and glyphs",
            vec![
                row("spinner", spinners.into(), cx),
                row("glyphs", glyphs.into(), cx),
            ],
            cx,
        ),
        section(
            "Arrow icon and avatar",
            vec![
                row("arrow", arrows.into(), cx),
                row("avatar", avatars(), cx),
            ],
            cx,
        ),
    ]
}

fn icon_rows(
    size: f32,
    cx: &App,
) -> Vec<AnyElement> {
    let icon = |name: &IconName| Icon::new(*name).size(size).into_any_element();
    IconName::ALL
        .chunks(ICONS_IN_A_ROW)
        .map(|names| row(format!("{size}"), names.iter().map(icon).collect(), cx))
        .collect()
}

fn avatars() -> Vec<AnyElement> {
    vec![
        Avatar::new("g-avatar").fallback("Q").into_any_element(),
        Avatar::new("g-avatar-missing")
            .fallback("R")
            .src("does-not-exist.png")
            .into_any_element(),
    ]
}
