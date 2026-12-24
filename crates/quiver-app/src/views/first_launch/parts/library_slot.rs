use gpui::prelude::*;
use gpui::{App, Entity};
use quiver_state::first_launch::{self, CardPointer, LibrarySlot};
use quiver_state::i18n::en::home as keys;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{GlyphKind, Icon, IconName, RowLook, StatusGlyph, TreeRow};

use crate::model::AppModel;
use crate::views::carried_arrow::CarriedArrow;
use crate::views::tiles;

const SLOT: &str = "first-launch.slot";
const ROW: &str = "first-launch.row";
const GLYPH: &str = "first-launch.row.glyph";
const ICON: f32 = 18.0;
const ICON_RADIUS: f32 = 4.0;

fn slot_now(
    app: &AppModel,
    is_over_sidebar: bool,
    cx: &App,
) -> LibrarySlot {
    let pointer = match (CarriedArrow::is_any_lifted(cx), is_over_sidebar) {
        (true, true) => CardPointer::DraggingOverSidebar,
        (true, false) => CardPointer::Dragging,
        (false, _) => app.card_pointer,
    };
    app.first_launch.library_slot(pointer)
}

pub fn library_slot(
    app: &Entity<AppModel>,
    is_over_sidebar: bool,
    cx: &App,
) -> TreeRow {
    let model = app.read(cx);
    match slot_now(model, is_over_sidebar, cx) {
        LibrarySlot::Outline => outline(model, RowLook::EmptySlot, "outline"),
        LibrarySlot::DarkOutline => outline(model, RowLook::LitSlot, "dark"),
        LibrarySlot::LandingRow => row(model, "landing"),
        LibrarySlot::Row => row(model, "busy").mark(Some(StatusGlyph::new(GLYPH, GlyphKind::Busy))),
    }
}

fn outline(
    app: &AppModel,
    look: RowLook,
    state: &'static str,
) -> TreeRow {
    let label = app.t(keys::FIRST_LAUNCH_SLOT);
    TreeRow::new(SLOT, Icon::new(IconName::Books), label.clone())
        .look(look)
        .child(probe(SLOT, Kind::Text, label, true, state))
}

fn row(
    app: &AppModel,
    state: &'static str,
) -> TreeRow {
    let card = first_launch::card(&app.translator);
    let icon = tiles::icon_of(&card).size(ICON).radius(ICON_RADIUS);
    TreeRow::new(ROW, icon, card.name.clone())
        .still(true)
        .child(probe(ROW, Kind::Text, card.name, true, state))
}
