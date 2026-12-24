use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, SharedString};
use quiver_state::collection::{CollectionPage, MemberCard};
use quiver_state::i18n::en::{design, sidebar};
use quiver_state::queries::keys::collection_key;
use quiver_ui::{CardGrid, SectionHeader, Tile, UnloadedTile};

use crate::model::AppModel;
use crate::views::collection::{CollectionView, COLUMNS, SCREEN};
use crate::views::tiles::tile;

const ABOVE: f32 = 40.0;

pub(in crate::views::collection) fn members(
    view: &CollectionView,
    count: usize,
    cx: &Context<CollectionView>,
) -> Div {
    let title = view.app.read(cx).t(sidebar::ARROWS);
    let (app, id, page) = (view.app.clone(), view.id.clone(), view.page.clone());
    let height = |width| Tile::height(width, false);
    let grid = CardGrid::new(count, COLUMNS, height, move |index, width, _, cx| {
        let CollectionPage::Shown { members, .. } = page.as_ref() else {
            return div().into_any_element();
        };
        match &members[index] {
            MemberCard::Arrow(card) => {
                tile(SCREEN, card.as_ref().clone(), width, &app, cx).into_any_element()
            }
            MemberCard::Unresolved { route, name } => {
                unresolved(route, name, width, &id, &app, cx).into_any_element()
            }
        }
    });
    div()
        .mt(px(ABOVE))
        .child(SectionHeader::new("collection-arrows", title))
        .child(grid)
}

fn unresolved(
    route: &str,
    name: &str,
    width: f32,
    collection: &str,
    app: &Entity<AppModel>,
    cx: &App,
) -> UnloadedTile {
    let model = app.read(cx);
    let failed = model.t(design::COLLECTION_UNRESOLVED_TITLE);
    let retry = model.t(design::COLLECTION_UNRESOLVED_RETRY);
    let queries = model.services.queries.clone();
    let key = collection_key(collection);
    let id = SharedString::from(format!("collection.unresolved.{route}"));
    UnloadedTile::new(id, width, name.to_owned(), failed, retry, move |_, _, _| {
        queries.invalidate(&key);
    })
}
