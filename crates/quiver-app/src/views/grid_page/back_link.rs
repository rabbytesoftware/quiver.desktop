use gpui::{AnyElement, App, Entity, IntoElement, SharedString};
use quiver_state::arrow_details::reading::identity_of;
use quiver_state::domain::CollectionListItem;
use quiver_state::i18n::en::{design, home, nav};
use quiver_state::namespace::name_in;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::tile::TileInput;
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
        Route::Home | Route::FirstLaunch => named(IconName::Compass, nav::DISCOVER),
        Route::Downloads => named(IconName::ArrowLineDown, nav::DOWNLOADS),
        Route::Library => named(IconName::Books, home::LIBRARY),
        Route::Recommended => named(IconName::ListBullets, design::POPULAR_TITLE),
        Route::Collections => named(IconName::ListBullets, home::COLLECTIONS),
        Route::Search { .. } | Route::Extensions { .. } => named(
            IconName::MagnifyingGlass,
            quiver_state::i18n::en::search::LABEL,
        ),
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
    let arrows = &app.services.arrows;
    let row = arrows.entry(&identity_of(arrows, namespace));
    let card = match &row {
        Some(row) => TileInput::from_arrow_entry(row),
        None => TileInput::arrow(namespace, name_in(namespace)),
    };
    let picture = tiles::icon_of(&card).size(BackLink::ARROW_ICON);
    (picture.into_any_element(), card.name)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::views::sidebar::testing::record;
    use crate::views::starting::testing::core_app;

    const STABLE: &str = "github.com/acme/game@stable";
    const NIGHTLY: &str = "github.com/acme/game@nightly";

    #[gpui::test]
    async fn the_way_back_to_a_version_that_was_switched_has_the_arrow_s_name(
        cx: &mut TestAppContext
    ) {
        let (app, _core) = core_app(cx).await;
        app.read_with(cx, |app, _| {
            let arrows = &app.services.arrows;
            arrows.set_catalog(&[record(STABLE, "The Game")]);
            assert_eq!(arrow(STABLE, app).1, "The Game");
            arrows.follow_replacement(STABLE, NIGHTLY);
            arrows.set_catalog(&[record(NIGHTLY, "The Game")]);
            assert_eq!(arrow(STABLE, app).1, "The Game");
        });
    }
}
