use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, ElementId, Entity, SharedString, Window};
use quiver_state::collection::{CollectionPage, MemberCard};
use quiver_state::i18n::en::{design, sidebar};
use quiver_state::queries::keys::collection_key;
use quiver_ui::{CardGrid, SectionHeader, Tile, UnloadedTile};

use crate::model::AppModel;
use crate::views::collection::{CollectionView, COLUMNS, SCREEN};
use crate::views::tiles::{tile, tile_id};

const ABOVE: f32 = 40.0;

pub(super) fn under_the_heading(
    cards: impl IntoElement,
    view: &CollectionView,
    cx: &Context<CollectionView>,
) -> Div {
    let title = view.app.read(cx).t(sidebar::ARROWS);
    div()
        .mt(px(ABOVE))
        .child(SectionHeader::new("collection-arrows", title))
        .child(cards)
}

pub(in crate::views::collection) fn members(
    view: &CollectionView,
    count: usize,
    cx: &Context<CollectionView>,
) -> Div {
    let (app, id, page) = (view.app.clone(), view.id.clone(), view.page.clone());
    let height = |_, width, _: &mut Window, _: &mut App| Tile::height(width);
    let own = page.clone();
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
    let grid = grid.recognising(move |holder, index| {
        let CollectionPage::Shown { members, .. } = own.as_ref() else {
            return false;
        };
        let id = match &members[index] {
            MemberCard::Arrow(card) => tile_id(SCREEN, &card.namespace),
            MemberCard::Unresolved { route, .. } => unresolved_id(route),
        };
        *holder == ElementId::from(SharedString::from(id))
    });
    under_the_heading(grid, view, cx)
}

fn unresolved_id(route: &str) -> String {
    format!("collection.unresolved.{route}")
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
    let id = SharedString::from(unresolved_id(route));
    UnloadedTile::new(id, width, name.to_owned(), failed, retry, move |_, _, _| {
        queries.invalidate(&key);
    })
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use crate::views::collection::tests::GAMES;
    use crate::views::collection::CollectionView;
    use crate::views::showing::{app_of_the_boards, is_shown, show};

    #[gpui::test]
    async fn a_member_that_did_not_resolve_keeps_its_place_among_the_cards(
        cx: &mut TestAppContext
    ) {
        let app = app_of_the_boards(cx).await;
        let shown = app.clone();
        let (_, window) = show(cx, |cx| CollectionView::new(shown, GAMES.into(), cx));
        for cell in [
            "collection.tile.github.com/rabbyte/minecraft",
            "collection.unresolved.github.com/rabbyte/ark-survival",
        ] {
            let is_there = is_shown(window, cell)
                || is_shown(window, &format!("{cell}@v1.21.4"))
                || is_shown(window, &format!("{cell}@v3.1.0"));
            assert!(is_there, "{cell}");
        }
    }
}
