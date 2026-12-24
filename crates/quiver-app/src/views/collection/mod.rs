mod following;
mod parts;

use gpui::prelude::*;
use gpui::{div, Context, Entity, Window};
use quiver_state::domain::CollectionDetail;
use quiver_state::queries::collection::fetch_collection_detail;
use quiver_state::queries::keys::collection_key;
use quiver_state::queries::Query;
use quiver_state::theme::NamedArt;

use crate::bridge::observe_store;
use crate::model::{AppModel, Route};
use crate::views::grid_page::{back_link, error_state, page, skeleton, start_feed, Feed};
use crate::views::measured_banner::MeasuredBanner;

const SCREEN: &str = "collection";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 4;

pub struct CollectionView {
    app: Entity<AppModel>,
    id: String,
    detail: Query<CollectionDetail>,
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
        observe_store(cx, detail.store());
        cx.observe_self(|view, cx| view.show_art(cx)).detach();
        let services = app.read(cx).services.clone();
        observe_store(cx, services.arrows.store());
        observe_store(cx, services.host.store());
        let banner = cx.new(|_| MeasuredBanner::default());
        cx.observe(&banner, |_, _, cx| cx.notify()).detach();
        let feed = read_detail(&app, &id, &detail, cx);
        Self {
            app,
            id,
            detail,
            is_follow_pending: false,
            banner,
            _feed: feed,
        }
    }

    fn show_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let read = self.detail.snapshot();
        if read.data.is_none() && read.error.is_none() {
            return;
        }
        let banner = read.data.and_then(|detail| detail.media.banner);
        let art = NamedArt::of_collection(&self.id, banner.as_deref());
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
        let read = self.detail.snapshot();
        let body = match (&read.data, &read.error) {
            (Some(detail), _) => div()
                .child(parts::hero(self, detail, window, cx))
                .child(parts::members(self, detail, window, cx)),
            (None, Some(_)) => error_state(SCREEN, collection_key(&self.id), &self.app, cx),
            (None, None) => skeleton(SCREEN, PLACEHOLDERS, COLUMNS, &self.app, window, cx),
        };
        let back = back_link(SCREEN, &self.app, cx);
        page(
            SCREEN,
            &self.app,
            div().child(back).child(parts::below_the_way_back(body)),
            cx,
        )
    }
}

#[cfg(test)]
mod tests;
