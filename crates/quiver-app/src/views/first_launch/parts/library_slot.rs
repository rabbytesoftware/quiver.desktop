use gpui::prelude::*;
use gpui::{App, Entity};
use quiver_state::first_launch::{self, CardPointer, LibrarySlot};
use quiver_state::i18n::en::home as keys;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{GlyphKind, Icon, IconName, RowLook, StatusGlyph, TreeRow};

use crate::model::AppModel;
use crate::views::carried_arrow::CarriedArrow;
use crate::views::row_note::row_note;
use crate::views::tiles;

const SLOT: &str = "first-launch.slot";
const ROW: &str = "first-launch.row";
const GLYPH: &str = "first-launch.row.glyph";
const ICON: f32 = 18.0;
const ICON_RADIUS: f32 = 4.0;

fn slot_now(
    app: &AppModel,
    while_carried: CardPointer,
    cx: &App,
) -> LibrarySlot {
    let pointer = match CarriedArrow::is_any_lifted(cx) {
        true => while_carried,
        false => app.card_pointer,
    };
    app.first_launch.library_slot(pointer)
}

pub fn library_slot(
    app: &Entity<AppModel>,
    while_carried: CardPointer,
    cx: &App,
) -> TreeRow {
    let model = app.read(cx);
    match slot_now(model, while_carried, cx) {
        LibrarySlot::Outline => outline(model, RowLook::EmptySlot, "outline"),
        LibrarySlot::DarkOutline => outline(model, RowLook::LitSlot, "dark"),
        LibrarySlot::LandingRow => row(model, "landing").look(RowLook::Nesting),
        LibrarySlot::Row => row(model, "busy")
            .look(RowLook::Selected)
            .note(Some(row_note(
                model.first_launch.row_line(&model.translator),
            )))
            .mark(Some(StatusGlyph::new(GLYPH, GlyphKind::Busy))),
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
