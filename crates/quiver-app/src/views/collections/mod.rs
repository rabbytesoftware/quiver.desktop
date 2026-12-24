use gpui::prelude::*;
use gpui::{Context, Entity, Window};
use quiver_state::collections::{collection_badge_label, sorted_collections};
use quiver_state::domain::CollectionListItem;
use quiver_state::i18n::en::home;
use quiver_state::queries::collection::fetch_followed_collections;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::queries::Query;
use quiver_state::tile::TileInput;

use crate::bridge::observe_store;
use crate::model::AppModel;
use crate::views::grid_page::{
    below_the_header, error_state, notice, page, page_header, skeleton, start_feed, Feed,
};
use crate::views::tiles::card_grid;

const SCREEN: &str = "collections";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 4;

pub struct CollectionsView {
    app: Entity<AppModel>,
    followed: Query<Vec<CollectionListItem>>,
    _feed: Option<Feed>,
}

impl CollectionsView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let followed = Query::default();
        observe_store(cx, followed.store());
        let feed = follow(&app, &followed, cx);
        Self {
            app,
            followed,
            _feed: feed,
        }
    }

    fn cards(
        &self,
        followed: &[CollectionListItem],
        cx: &Context<Self>,
    ) -> Vec<TileInput> {
        let translator = self.app.read(cx).translator;
        sorted_collections(followed)
            .iter()
            .map(|item| {
                let badge = collection_badge_label(&translator, item.arrow_count);
                TileInput::from_collection_item(item, badge)
            })
            .collect()
    }
}

pub fn follow<V: 'static>(
    app: &Entity<AppModel>,
    followed: &Query<Vec<CollectionListItem>>,
    cx: &Context<V>,
) -> Option<Feed> {
    let app = app.read(cx);
    if app.demo {
        crate::demo::collections::seed_followed(followed);
        return None;
    }
    let key = followed_collections_key();
    let feed = start_feed(&app.services, followed.clone(), key, |api| async move {
        fetch_followed_collections(api.as_ref()).await
    });
    Some(feed)
}

impl Render for CollectionsView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let read = self.followed.snapshot();
        let app = self.app.read(cx);
        let title = app.t(home::COLLECTIONS);
        let body = match (read.data.as_deref(), read.error.is_some()) {
            (None, true) => error_state(SCREEN, followed_collections_key(), &self.app, cx),
            (None, false) => below_the_header(skeleton(
                SCREEN,
                PLACEHOLDERS,
                COLUMNS,
                &self.app,
                window,
                cx,
            )),
            (Some([]), _) => notice("collections.empty", app.t(home::EMPTY_TITLE), None),
            (Some(followed), _) => {
                let cards = self.cards(followed, cx);
                let grid = card_grid(SCREEN, cards, COLUMNS, &self.app, window, cx);
                below_the_header(grid)
            }
        };
        let header = page_header(SCREEN, title, &self.app, cx);
        page(SCREEN, &self.app, header.child(body), cx)
    }
}

#[cfg(test)]
mod tests;
