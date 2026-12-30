use gpui::{App, Entity, SharedString};
use quiver_state::domain::Extends;
use quiver_state::i18n::en::design;
use quiver_state::i18n::Params;
use quiver_state::namespace::{bare_namespace, name_in};
use quiver_state::tile::{stars_text, TileCorner, TileInput, TileModel};
use quiver_ui::{ParentBadge, TileStrip};

use super::face;
use crate::model::{AppModel, Route};

pub fn strip(
    id: &str,
    model: &TileModel,
    app: &Entity<AppModel>,
    cx: &App,
) -> TileStrip {
    let icon = face::art(model).arrow_icon();
    let made = app.read(cx).t(design::TILE_AUTO_MADE);
    let strip = TileStrip::new(icon, model.version.clone());
    let strip = match model.auto_made {
        Some(auto_made) => strip.auto_made(auto_made.level.map(face::level), made),
        None => strip,
    };
    let strip = strip.stars(model.stars.map(|count| stars_text(count).into()));
    match &model.corner {
        TileCorner::Platforms(marks) => {
            let (systems, own) = face::systems(marks);
            strip.systems(systems, own)
        }
        TileCorner::Extension(extends) => strip.parent(Some(parent(id, extends, app, cx))),
    }
}

fn parent(
    id: &str,
    extends: &Extends,
    app: &Entity<AppModel>,
    cx: &App,
) -> ParentBadge {
    let model = app.read(cx);
    let row = model.services.arrows.row_named(&extends.namespace);
    let card = match &row {
        Some(row) => TileInput::from_arrow_entry(row),
        None => TileInput::arrow(&extends.namespace, name_in(&extends.namespace)),
    };
    let icon = face::icon_of(&card);
    let (app, page) = (app.clone(), bare_namespace(&extends.namespace).to_owned());
    let id = SharedString::from(format!("{id}-parent"));
    let name = Params::new().with("name", card.name.clone());
    let tip = model.translator.t_with(design::TILE_EXTENSION_FOR, &name);
    ParentBadge::new(id, card.name, icon)
        .tip(tip)
        .on_click(move |_, _, cx| {
            let route = Route::arrow(page.clone());
            app.update(cx, |model, cx| model.navigate(route, cx));
        })
}
