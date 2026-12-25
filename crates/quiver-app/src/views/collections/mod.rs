mod media_feed;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{Context, Div, Entity, Window};
use quiver_state::collections::{give_media, CollectionsPage};
use quiver_state::domain::CollectionListItem;
use quiver_state::i18n::en::home;
use quiver_state::page_state::PageState;
use quiver_state::queries::collection::fetch_followed_collections;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::queries::Query;

use self::media_feed::start_media_feed;
use crate::bridge::follow_store;
use crate::model::AppModel;
use crate::views::grid_page::{
    below_the_header, below_the_way_back, failed_read, notice, page, page_header, placeholders,
    start_feed, Feed,
};
use crate::views::tiles::Cards;

const SCREEN: &str = "collections";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 8;

pub struct CollectionsView {
    app: Entity<AppModel>,
    followed: Query<Vec<CollectionListItem>>,
    page: Rc<CollectionsPage>,
    _feeds: Option<[Feed; 2]>,
}

impl CollectionsView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let followed = Query::default();
        follow_store(cx, followed.store(), Self::refresh);
        let feeds = follow(&app, &followed, cx);
        let mut view = Self {
            app,
            followed,
            page: Rc::default(),
            _feeds: feeds,
        };
        view.refresh(cx);
        view
    }

    fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let translator = self.app.read(cx).translator;
        let page = CollectionsPage::of(&self.followed.snapshot(), &translator);
        if *self.page != page {
            self.page = Rc::new(page);
            cx.notify();
        }
    }

    fn failed(
        &self,
        cx: &Context<Self>,
    ) -> Div {
        let key = followed_collections_key();
        let failed = failed_read(SCREEN, key, &self.app, cx);
        below_the_way_back(SCREEN, failed, &self.app, cx)
    }
}

pub fn follow<V: 'static>(
    app: &Entity<AppModel>,
    followed: &Query<Vec<CollectionListItem>>,
    cx: &Context<V>,
) -> Option<[Feed; 2]> {
    let app = app.read(cx);
    if app.demo {
        crate::demo::collections::seed_followed(followed);
        return None;
    }
    let key = followed_collections_key();
    let queries = app.services.queries.clone();
    let list = start_feed(&app.services, followed.clone(), key, move |api| {
        let queries = queries.clone();
        async move {
            let mut list = fetch_followed_collections(api.as_ref()).await?;
            let known: Vec<CollectionListItem> = queries
                .get_data(&followed_collections_key())
                .unwrap_or_default();
            give_media(&mut list, |namespace| {
                let known = known.iter().find(|item| item.namespace == namespace);
                known.map(|item| item.media.clone())
            });
            Ok(list)
        }
    });
    let media = start_media_feed(&app.services, followed.clone());
    Some([list, media])
}

impl Render for CollectionsView {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.read(cx);
        let title = app.t(home::COLLECTIONS);
        let body = match self.page.state {
            PageState::Failed => return page(SCREEN, &self.app, self.failed(cx), cx),
            PageState::Loading => below_the_header(placeholders(SCREEN, PLACEHOLDERS, COLUMNS)),
            PageState::Empty => notice("collections.empty", app.t(home::EMPTY_TITLE), None),
            PageState::Shown => {
                let shown = self.page.clone();
                let cards = Cards {
                    screen: SCREEN,
                    count: shown.cards.len(),
                    columns: COLUMNS,
                    has_heading: false,
                };
                below_the_header(cards.grid(&self.app, move |index| shown.cards[index].clone()))
            }
        };
        let header = page_header(SCREEN, title, &self.app, cx);
        page(SCREEN, &self.app, header.child(body), cx)
    }
}

#[cfg(test)]
mod tests;
