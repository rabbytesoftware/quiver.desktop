use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Div};

use super::layout::{gid, row, section};
use crate::{
    ArrowIcon, Badge, BadgeTone, GlyphKind, Level, LevelMeter, ParentBadge, System, Tile,
    TileAction, TileArt, TileStrip,
};

const WIDTH: f32 = 288.0;
const COLUMN_GAP: f32 = 14.0;
const METER_WIDTH: f32 = 240.0;
const EVERY_SYSTEM: [System; 3] = [System::Linux, System::MacOs, System::Windows];
const LEVELS: [(&str, Level); 3] = [
    ("Low", Level::Low),
    ("Medium", Level::Medium),
    ("High", Level::High),
];

pub(super) fn page(cx: &App) -> Vec<AnyElement> {
    let states = vec![
        tile("PostgreSQL", 255.0)
            .action(Some(TileAction::new("Start", |_, _, _| {})))
            .into_any_element(),
        tile("Caddy", 145.0)
            .progress(Some(0.4))
            .badge(Some(
                Badge::new("Updating").glyph("g-tile-busy", GlyphKind::Busy),
            ))
            .into_any_element(),
        tile("Syncthing", 200.0)
            .badge(Some(
                Badge::new("Needs attention")
                    .tone(BadgeTone::Attention)
                    .glyph("g-tile-attention", GlyphKind::NeedsAttention),
            ))
            .into_any_element(),
    ];
    let strips = vec![
        strip(plain_strip()),
        strip(plain_strip().auto_made(Some(Level::Medium))),
        strip(plain_strip().parent(Some(parent()))),
    ];
    let meters = LEVELS.map(|(word, level)| {
        div()
            .w(px(METER_WIDTH))
            .child(LevelMeter::new(level, word))
            .into_any_element()
    });
    vec![
        section("Tile", vec![side_by_side(states)], cx),
        section("Tile strip", vec![side_by_side(strips)], cx),
        section("Level meter", vec![row("levels", meters.into(), cx)], cx),
    ]
}

fn side_by_side(tiles: Vec<AnyElement>) -> AnyElement {
    row_of(tiles).into_any_element()
}

fn row_of(tiles: Vec<AnyElement>) -> Div {
    div().flex().gap(px(COLUMN_GAP)).children(tiles)
}

fn tile(
    name: &'static str,
    hue: f32,
) -> Tile {
    let art = TileArt::new(name, "rabbytesoftware", name[..1].to_owned(), hue);
    let source = format!("github.com/rabbytesoftware/{name}");
    Tile::new(gid(format!("g-tile-{name}")), source, WIDTH, art)
        .strip(plain_strip())
        .caption("PostgreSQL 17 with the timescale extension preinstalled.")
}

fn plain_strip() -> TileStrip {
    TileStrip::new(ArrowIcon::new("P", 255.0), "17.2.0")
        .systems(EVERY_SYSTEM.into(), Some(System::MacOs))
        .stars(Some("1.2K".into()))
}

fn parent() -> ParentBadge {
    ParentBadge::new("g-parent", "Brave", ArrowIcon::new("B", 30.0))
}

fn strip(strip: TileStrip) -> AnyElement {
    div()
        .relative()
        .w(px(WIDTH))
        .h(px(30.))
        .child(strip)
        .into_any_element()
}
