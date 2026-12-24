use gpui::prelude::*;
use gpui::{div, px, AnyElement, App};

use super::layout::{gid, row, section};
use crate::{
    ArrowIcon, CardGrid, FilterRow, IconName, NavRow, SectionRow, Tile, TileArt, UnloadedTile,
    WordButton,
};

const GRID_WIDTH: f32 = 1000.0;
const GRID_COLUMNS: usize = 4;
const GRID_CARDS: usize = 6;
const FILTERS_WIDTH: f32 = 190.0;
const HUE_STEP: f32 = 50.0;

pub(super) fn grid() -> AnyElement {
    let height = |width| Tile::height(width, false);
    let grid = CardGrid::new(
        "g-grid",
        GRID_CARDS,
        GRID_COLUMNS,
        height,
        |index, width, _, _| {
            let id = gid(format!("g-grid-{index}"));
            if index + 1 == GRID_CARDS {
                let (name, failure) = ("ark-survival", "This arrow didn’t load");
                let tile = UnloadedTile::new(id, width, name, failure, "Try again", |_, _, _| {});
                return tile.into_any_element();
            }
            let art = TileArt::new("Caddy", "rabbytesoftware", "C", index as f32 * HUE_STEP);
            Tile::new(id, "github.com/rabbytesoftware/caddy", width, art).into_any_element()
        },
    );
    div().w(px(GRID_WIDTH)).child(grid).into_any_element()
}

pub(super) fn filters(cx: &App) -> Vec<AnyElement> {
    let rows = div()
        .w(px(FILTERS_WIDTH))
        .child(FilterRow::new("g-filter", "Themes", 12, |_, _, _| {}))
        .child(FilterRow::new("g-filter-on", "Plugins", 4, |_, _, _| {}).selected(true))
        .child(
            FilterRow::new("g-filter-app", "Brave", 0, |_, _, _| {})
                .picture(ArrowIcon::new("B", HUE_STEP).size(FilterRow::PICTURE))
                .dim(true),
        );
    let sections = div()
        .w(px(FILTERS_WIDTH))
        .child(SectionRow::new("g-row", IconName::Info, "General", |_, _, _| {}).selected(true))
        .child(SectionRow::new(
            "g-row-next",
            IconName::Gear,
            "Variables",
            |_, _, _| {},
        ));
    let places = div()
        .w(px(FILTERS_WIDTH))
        .child(NavRow::new("g-nav", IconName::Gear, "General", |_, _, _| {}).selected(true))
        .child(NavRow::new(
            "g-nav-next",
            IconName::Cpu,
            "Engine",
            |_, _, _| {},
        ));
    let words = vec![
        WordButton::new("g-word", "Name", |_, _, _| {}).into_any_element(),
        WordButton::new("g-word-on", "Relevance", |_, _, _| {})
            .selected(true)
            .into_any_element(),
        WordButton::new("g-word-line", "Clear", |_, _, _| {})
            .underlined()
            .into_any_element(),
        WordButton::new("g-word-mono", "2 sources", |_, _, _| {})
            .mono()
            .into_any_element(),
    ];
    vec![
        section(
            "FilterRow",
            vec![row("plain, chosen, dim", vec![rows.into_any_element()], cx)],
            cx,
        ),
        section(
            "SectionRow",
            vec![row("chosen, plain", vec![sections.into_any_element()], cx)],
            cx,
        ),
        section(
            "NavRow",
            vec![row("chosen, plain", vec![places.into_any_element()], cx)],
            cx,
        ),
        section(
            "WordButton",
            vec![row("plain, chosen, underlined, mono", words, cx)],
            cx,
        ),
    ]
}
