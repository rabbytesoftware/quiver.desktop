use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, SharedString, Window};
use quiver_state::collection::{member_cards, MemberCard};
use quiver_state::domain::CollectionDetail;
use quiver_state::i18n::en::{design, sidebar};
use quiver_state::queries::keys::collection_key;
use quiver_state::tile::columns_that_fit;
use quiver_ui::{CardGrid, SectionHeader, Tile, UnloadedTile};

use crate::model::AppModel;
use crate::views::collection::{CollectionView, COLUMNS, SCREEN};
use crate::views::grid_page::content_width;
use crate::views::tiles::tile;

const ABOVE: f32 = 40.0;

pub(in crate::views::collection) fn members(
    view: &CollectionView,
    detail: &CollectionDetail,
    window: &Window,
    cx: &Context<CollectionView>,
) -> Div {
    let app = view.app.read(cx);
    let title = app.t(sidebar::ARROWS);
    let library = app.services.arrows.entries();
    let cards: Rc<[MemberCard]> = member_cards(&detail.arrows, &library).into();
    let columns = columns_that_fit(COLUMNS, content_width(app, window));
    let (app, id) = (view.app.clone(), view.id.clone());
    let height = |width| Tile::height(width, false);
    let grid = CardGrid::new(
        cards.len(),
        columns,
        height,
        move |index, width, _, cx| match &cards[index] {
            MemberCard::Arrow(card) => tile(SCREEN, card, width, &app, cx).into_any_element(),
            MemberCard::Unresolved { route, name } => {
                unresolved(route, name, width, &id, &app, cx).into_any_element()
            }
        },
    );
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
