use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Div};

use super::layout::{gid, row, section};
use crate::{
    ArrowIcon, ArtHeader, Badge, BadgeTone, BannerNotice, BannerRole, Button, ButtonSize,
    ButtonTone, ForgeIcon, GlyphKind, HostedText, IconName, LargeCard, LargeCardFit, Level,
    LevelMeter, ParentBadge, RoundButton, System, Tile, TileAction, TileArt, TileStrip,
};

const WIDTH: f32 = 288.0;
const LARGE_WIDTH: f32 = 1000.0;
const HEADER_WIDTH: f32 = 820.0;
const HEADER_ART: f32 = 240.0;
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
            .actions([TileAction::new("g-tile-start", "Start", |_, _, _| {})])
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
    let queued = tile("Blender", 60.0)
        .heading(Some("Install · 4.2.1".into()))
        .caption("312.4 MB")
        .badge(Some(Badge::new("Next")))
        .actions([
            TileAction::new("g-tile-now", "Download now", |_, _, _| {})
                .icon(IconName::ArrowLineDown),
            TileAction::new("g-tile-cancel", "Cancel", |_, _, _| {}).icon(IconName::XBold),
        ]);
    let strips = vec![
        strip(plain_strip()),
        strip(plain_strip().auto_made(Some(Level::Medium), "Auto-made")),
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
        section("Two actions", vec![queued.into_any_element()], cx),
        section(
            "Large card",
            vec![
                large_card("g-large-card", None, cx),
                large_card("g-large-told", Some(told(cx)), cx),
            ],
            cx,
        ),
        section("Header of a dialog", vec![art_header()], cx),
        section("Card grid", vec![super::lists::grid()], cx),
        section("Tile strip", vec![side_by_side(strips)], cx),
        section("Level meter", vec![row("levels", meters.into(), cx)], cx),
    ]
}

fn postgres() -> TileArt {
    TileArt::new("PostgreSQL", "rabbytesoftware", "P", 255.0)
}

fn told(cx: &App) -> BannerNotice {
    let size = LargeCardFit::page(LARGE_WIDTH).description;
    let line = "Couldn’t start PostgreSQL: the port 5432 is taken";
    BannerNotice::new(
        "g-large-notice",
        line,
        size,
        LargeCard::ink(&postgres(), None, cx),
    )
    .action("Configure", |_, _, _| {})
    .on_close("Close", |_, _, _| {})
}

fn art_header() -> AnyElement {
    let header = ArtHeader::new(HEADER_ART, postgres(), None)
        .source(HostedText::on(
            ForgeIcon::GitHub,
            "rabbytesoftware/postgres@17.2.0",
        ))
        .on_close("g-header-close", "Close", |_, _, _| {});
    div().w(px(HEADER_WIDTH)).child(header).into_any_element()
}

fn large_card(
    id: &'static str,
    notice: Option<BannerNotice>,
    cx: &App,
) -> AnyElement {
    let ink = LargeCard::ink(&postgres(), None, cx);
    let fit = LargeCardFit::page(LARGE_WIDTH);
    let open = RoundButton::new(
        gid(format!("{id}-open")),
        IconName::ArrowUpRight,
        "Open details",
        ink,
        |_, _, _| {},
    );
    let install = Button::new(gid(format!("{id}-install")))
        .tone(ButtonTone::Banner(BannerRole::Main, ink))
        .size(ButtonSize::Large)
        .label("Install");
    let card = LargeCard::new(id, fit, postgres(), None)
        .source(HostedText::on(
            ForgeIcon::GitHub,
            "rabbytesoftware/postgres@17.2.0",
        ))
        .description("PostgreSQL 17 with the timescale extension preinstalled.")
        .notice(notice)
        .child(install)
        .details(open);
    div().w(px(LARGE_WIDTH)).child(card).into_any_element()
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
