use gpui::{AnyElement, App, Entity, IntoElement, SharedString};
use quiver_state::arrow_details::reading::identity_of;
use quiver_state::domain::CollectionListItem;
use quiver_state::i18n::en::{design, home, nav};
use quiver_state::namespace::name_in;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::tile::TileInput;
use quiver_ui::{BackLink, Icon, IconName};

use super::way_back::WayBack;
use crate::model::{AppModel, Route};
use crate::views::tiles;

pub fn back_link(
    screen: &str,
    app: &Entity<AppModel>,
    cx: &App,
) -> BackLink {
    let model = app.read(cx);
    let previous = model.history.previous();
    let has_previous = previous.is_some();
    let way = match previous {
        Some(route) => WayBack {
            to: route.clone(),
            icon: model.history.icon_of_the_previous().map(str::to_owned),
        },
        None => WayBack::above(model.route()),
    };
    let (picture, name) = shown(&way, model);
    let to = way.to;
    let words = model.t(nav::BACK_TO);
    let (id, app) = (SharedString::from(format!("{screen}.back")), app.clone());
    BackLink::new(id, words, picture, name, move |_, _, cx| {
        app.update(cx, |model, cx| match has_previous {
            true => model.back(cx),
            false => model.navigate(to.clone(), cx),
        });
    })
}

fn shown(
    way: &WayBack,
    app: &AppModel,
) -> (AnyElement, String) {
    let named = |icon: IconName, key| {
        let picture = Icon::new(icon).size(BackLink::PAGE_ICON);
        (picture.into_any_element(), app.t(key))
    };
    match &way.to {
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
        Route::Arrow { namespace } => arrow(namespace, way.icon.clone(), app),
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
    known_icon: Option<String>,
    app: &AppModel,
) -> (AnyElement, String) {
    let card = card_of(namespace, known_icon, app);
    let picture = tiles::icon_of(&card).size(BackLink::ARROW_ICON);
    (picture.into_any_element(), card.name)
}

fn card_of(
    namespace: &str,
    known_icon: Option<String>,
    app: &AppModel,
) -> TileInput {
    let arrows = &app.services.arrows;
    let row = arrows.entry(&identity_of(arrows, namespace));
    let card = match &row {
        Some(row) => TileInput::from_arrow_entry(row),
        None => TileInput::arrow(namespace, name_in(namespace)),
    };
    TileInput {
        icon: card.icon.or(known_icon),
        ..card
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::search::{AppInField, SearchPath};
    use quiver_state::theme::{NamedArt, PageArt};

    use super::*;
    use crate::views::sidebar::testing::record;
    use crate::views::starting::testing::core_app;

    const STABLE: &str = "github.com/acme/game@stable";
    const NIGHTLY: &str = "github.com/acme/game@nightly";
    const OTHER: &str = "github.com/acme/other@stable";

    #[gpui::test]
    async fn the_way_back_to_a_version_that_was_switched_has_the_arrow_s_name(
        cx: &mut TestAppContext
    ) {
        let (app, _core) = core_app(cx).await;
        app.read_with(cx, |app, _| {
            let arrows = &app.services.arrows;
            arrows.set_catalog(&[record(STABLE, "The Game")]);
            assert_eq!(card_of(STABLE, None, app).name, "The Game");
            arrows.follow_replacement(STABLE, NIGHTLY);
            arrows.set_catalog(&[record(NIGHTLY, "The Game")]);
            assert_eq!(card_of(STABLE, None, app).name, "The Game");
        });
    }

    fn way_back(app: &AppModel) -> TileInput {
        let Some(Route::Arrow { namespace }) = app.history.previous() else {
            panic!("the page before is no arrow's");
        };
        let icon = app.history.icon_of_the_previous();
        card_of(namespace, icon.map(str::to_owned), app)
    }

    fn page_with(icon: Option<&str>) -> NamedArt {
        NamedArt::Opened(PageArt {
            namespace: STABLE.into(),
            banner: None,
            icon: icon.map(Into::into),
        })
    }

    #[gpui::test]
    async fn the_way_back_to_an_arrow_outside_the_library_has_the_icon_of_its_page(
        cx: &mut TestAppContext
    ) {
        let (app, _core) = core_app(cx).await;
        for icon in [None, Some("game.png")] {
            app.update(cx, |app, cx| {
                app.navigate(Route::arrow(STABLE), cx);
                app.name_art(Route::arrow(STABLE), page_with(icon), cx);
                app.navigate(Route::arrow(OTHER), cx);
                let wanted = TileInput {
                    icon: icon.map(Into::into),
                    ..TileInput::arrow(STABLE, "game")
                };
                assert_eq!(way_back(app), wanted);
                app.back(cx);
            });
        }
    }

    #[gpui::test]
    async fn an_arrow_that_leaves_the_library_while_its_page_is_open_keeps_its_icon(
        cx: &mut TestAppContext
    ) {
        let (app, _core) = core_app(cx).await;
        app.update(cx, |app, cx| {
            let arrows = app.services.arrows.clone();
            arrows.set_catalog(&[record(STABLE, "The Game")]);
            app.navigate(Route::arrow(STABLE), cx);
            app.name_art(Route::arrow(STABLE), page_with(Some("game.png")), cx);
            arrows.set_catalog(&[]);
            app.navigate(Route::arrow(OTHER), cx);
            assert_eq!(way_back(app).icon.as_deref(), Some("game.png"));
        });
    }

    #[test]
    fn the_way_up_from_the_extensions_of_an_app_has_the_icon_of_the_app() {
        let extensions = Route::results(SearchPath::in_app(
            AppInField {
                namespace: STABLE.into(),
                name: "The Game".into(),
                icon: Some("game.png".into()),
                accepts: Vec::new(),
            },
            "",
        ));
        let wanted = WayBack {
            to: Route::arrow(STABLE),
            icon: Some("game.png".into()),
        };
        assert_eq!(WayBack::above(&extensions), wanted);
    }
}
