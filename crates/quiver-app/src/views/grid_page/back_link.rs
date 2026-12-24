use gpui::{AnyElement, App, Entity, IntoElement, SharedString};
use quiver_state::domain::CollectionListItem;
use quiver_state::i18n::en::{design, home, nav};
use quiver_state::library::rows::row_named;
use quiver_state::namespace::name_in;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::{BackLink, Icon, IconName};

use crate::model::{AppModel, Route};
use crate::views::tiles;

pub fn back_link(
    screen: &str,
    app: &Entity<AppModel>,
    cx: &App,
) -> BackLink {
    let model = app.read(cx);
    let previous = model.history.previous();
    let to = previous
        .cloned()
        .unwrap_or_else(|| page_above(model.route()));
    let has_previous = previous.is_some();
    let (picture, name) = shown(&to, model);
    let words = model.t(nav::BACK_TO);
    let (id, app) = (SharedString::from(format!("{screen}.back")), app.clone());
    BackLink::new(id, words, picture, name, move |_, _, cx| {
        app.update(cx, |model, cx| match has_previous {
            true => model.back(cx),
            false => model.navigate(to.clone(), cx),
        });
    })
}

fn page_above(page: &Route) -> Route {
    match page {
        Route::Extensions { app, .. } => Route::arrow(app.namespace.clone()),
        _ => Route::Home,
    }
}

fn shown(
    page: &Route,
    app: &AppModel,
) -> (AnyElement, String) {
    let named = |icon: IconName, key| {
        let picture = Icon::new(icon).size(BackLink::PAGE_ICON);
        (picture.into_any_element(), app.t(key))
    };
    match page {
        Route::Home => named(IconName::Compass, nav::DISCOVER),
        Route::Downloads => named(IconName::ArrowLineDown, nav::DOWNLOADS),
        Route::Library => named(IconName::Books, home::LIBRARY),
        Route::Recommended => named(IconName::ListBullets, design::POPULAR_TITLE),
        Route::Collections => named(IconName::ListBullets, home::COLLECTIONS),
        Route::Search { .. } | Route::Extensions { .. } => named(
            IconName::MagnifyingGlass,
            quiver_state::i18n::en::search::LABEL,
        ),
        Route::Remote => named(IconName::HardDrives, nav::REMOTE),
        Route::Settings { .. } => named(IconName::Gear, nav::SETTINGS),
        Route::Collection { id } => {
            let picture = Icon::new(IconName::Books).size(BackLink::PAGE_ICON);
            (picture.into_any_element(), collection_name(id, app))
        }
        Route::Arrow { namespace } => arrow(namespace, app),
    }
}

fn collection_name(
    id: &str,
    app: &AppModel,
) -> String {
    let queries = &app.services.queries;
    let followed: Option<Vec<CollectionListItem>> = queries.get_data(&followed_collections_key());
    followed
        .into_iter()
        .flatten()
        .find(|collection| collection.namespace == id)
        .map_or_else(|| name_in(id).to_owned(), |collection| collection.name)
}

fn arrow(
    namespace: &str,
    app: &AppModel,
) -> (AnyElement, String) {
    let rows = app.services.arrows.entries();
    let card = match row_named(&rows, namespace) {
        Some(row) => TileInput::from_arrow_entry(row),
        None => TileInput::arrow(namespace, name_in(namespace)),
    };
    let icon = tiles::art(&build_tile(&card)).arrow_icon();
    let picture = icon.size(BackLink::ARROW_ICON).into_any_element();
    (picture, card.name)
}
