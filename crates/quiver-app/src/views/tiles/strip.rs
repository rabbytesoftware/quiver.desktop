use gpui::{App, Entity, SharedString};
use quiver_state::domain::Extends;
use quiver_state::library::rows::row_named;
use quiver_state::namespace::{bare_namespace, name_in};
use quiver_state::tile::{build_tile, stars_text, TileCorner, TileInput, TileModel};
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
    let strip = TileStrip::new(icon, model.version.clone())
        .auto_made(model.level.map(face::level))
        .stars(model.stars.map(|count| stars_text(count).into()));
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
    let rows = app.read(cx).services.arrows.entries();
    let input = match row_named(&rows, &extends.namespace) {
        Some(row) => TileInput::from_arrow_entry(row),
        None => TileInput::arrow(&extends.namespace, name_in(&extends.namespace)),
    };
    let icon = face::art(&build_tile(&input)).arrow_icon();
    let (app, page) = (app.clone(), bare_namespace(&extends.namespace).to_owned());
    ParentBadge::new(SharedString::from(format!("{id}-parent")), input.name, icon).on_click(
        move |_, _, cx| {
            let route = Route::arrow(page.clone());
            app.update(cx, |model, cx| model.navigate(route, cx));
        },
    )
}
