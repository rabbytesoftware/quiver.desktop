mod follow_asked;
mod following;
mod parts;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, Context, Entity, Window};
use quiver_state::collection::CollectionPage;
use quiver_state::domain::CollectionDetail;
use quiver_state::queries::collection::fetch_collection_detail;
use quiver_state::queries::keys::collection_key;
use quiver_state::queries::Query;
use quiver_state::theme::NamedArt;

use crate::bridge::{follow_store, observe_store};
use crate::model::{AppModel, Route};
use crate::views::grid_page::{back_link, failed_read, page, placeholders, start_feed, Feed};
use crate::views::measured_banner::MeasuredBanner;

const SCREEN: &str = "collection";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 4;

pub struct CollectionView {
    app: Entity<AppModel>,
    id: String,
    detail: Query<CollectionDetail>,
    page: Rc<CollectionPage>,
    is_follow_pending: bool,
    banner: Entity<MeasuredBanner>,
    _feed: Option<Feed>,
}

impl CollectionView {
    pub fn new(
        app: Entity<AppModel>,
        id: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let detail = Query::default();
        follow_store(cx, detail.store(), Self::refresh);
        let services = app.read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::refresh);
        observe_store(cx, services.downloads.store());
        observe_store(cx, services.host.store());
        let banner = cx.new(|_| MeasuredBanner::default());
        cx.observe(&banner, |_, _, cx| cx.notify()).detach();
        let feed = read_detail(&app, &id, &detail, cx);
        let mut view = Self {
            app,
            id,
            detail,
            page: Rc::default(),
            is_follow_pending: false,
            banner,
            _feed: feed,
        };
        view.refresh(cx);
        view
    }

    fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let library = self.app.read(cx).services.arrows.entries();
        let page = CollectionPage::of(self.detail.snapshot(), &library);
        if *self.page == page {
            return;
        }
        self.page = Rc::new(page);
        self.show_art(cx);
        cx.notify();
    }

    fn show_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let banner = self.page.banner();
        self.banner.update(cx, |shown, cx| shown.follow(banner, cx));
        if *self.page == CollectionPage::Loading {
            return;
        }
        let art = NamedArt::of_collection(&self.id, banner);
        let page = Route::Collection {
            id: self.id.clone(),
        };
        self.app.update(cx, |app, cx| app.name_art(page, art, cx));
    }
}

fn read_detail(
    app: &Entity<AppModel>,
    id: &str,
    detail: &Query<CollectionDetail>,
    cx: &Context<CollectionView>,
) -> Option<Feed> {
    let app = app.read(cx);
    if app.demo {
        crate::demo::collections::seed_detail(detail, id);
        return None;
    }
    let namespace = id.to_owned();
    let feed = start_feed(
        &app.services,
        detail.clone(),
        collection_key(id),
        move |api| {
            let namespace = namespace.clone();
            async move { fetch_collection_detail(api.as_ref(), &namespace).await }
        },
    );
    Some(feed)
}

impl Render for CollectionView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let body = match self.page.as_ref() {
            CollectionPage::Shown { detail, members } => div()
                .child(parts::hero(self, detail, window, cx))
                .child(parts::members(self, members.len(), cx)),
            CollectionPage::Failed => failed_read(SCREEN, collection_key(&self.id), &self.app, cx),
            CollectionPage::Loading => placeholders(SCREEN, PLACEHOLDERS, COLUMNS),
        };
        let back = back_link(SCREEN, &self.app, cx);
        let below = parts::below_the_way_back(body);
        page(SCREEN, &self.app, div().child(back).child(below), cx)
    }
}

#[cfg(test)]
mod tests;
