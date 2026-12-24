mod parts;

use gpui::prelude::*;
use gpui::{Context, Entity, Window};
use quiver_state::domain::{CollectionListItem, ConnectionStatus, Home};
use quiver_state::home::{build_home, HomeInput, HomeModel};
use quiver_state::queries::Query;
use quiver_state::store::CatalogStatus;
use quiver_state::theme::{NamedArt, PageArt};

use crate::bridge::observe_store;
use crate::model::{AppModel, Route};
use crate::views::collections;
use crate::views::grid_page::{page, Feed};
use crate::views::measured_banner::MeasuredBanner;

const SCREEN: &str = "home";

pub struct HomeView {
    app: Entity<AppModel>,
    category: Option<String>,
    followed: Query<Vec<CollectionListItem>>,
    banner: Entity<MeasuredBanner>,
    _followed_feed: Option<Feed>,
}

impl HomeView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        let home = app.read(cx).home.store().clone();
        observe_store(cx, &home);
        observe_store(cx, services.arrows.store());
        observe_store(cx, services.status.store());
        observe_store(cx, services.downloads.store());
        observe_store(cx, services.host.store());
        let followed = Query::default();
        observe_store(cx, followed.store());
        let banner = cx.new(|_| MeasuredBanner::default());
        cx.observe(&banner, |_, _, cx| cx.notify()).detach();
        cx.observe_self(|view, cx| view.show_art(cx)).detach();
        let followed_feed = collections::follow(&app, &followed, cx);
        let view = Self {
            app,
            category: None,
            followed,
            banner,
            _followed_feed: followed_feed,
        };
        view.show_art(cx);
        view
    }

    fn model(
        &self,
        cx: &Context<Self>,
    ) -> HomeModel {
        let app = self.app.read(cx);
        let (catalog, arrows) = app.services.arrows.with_status();
        let home = app.home.snapshot();
        let followed = self.followed.snapshot();
        build_home(&HomeInput {
            arrows: &arrows,
            collections: followed.data.as_deref().unwrap_or_default(),
            home: home.data.as_ref(),
            category: self.category.as_deref(),
            catalog,
            is_connected: app.services.status.status() == ConnectionStatus::Ready,
            home_failed: home.error.is_some(),
            collections_loading: followed.data.is_none() && followed.error.is_none(),
            home_loading: home.loading && home.data.is_none(),
            show_self_components: app.show_self_components,
        })
    }

    fn is_unreachable(
        &self,
        cx: &Context<Self>,
    ) -> bool {
        let app = self.app.read(cx);
        let (catalog, arrows) = app.services.arrows.with_status();
        let home = app.home.snapshot();
        let is_connected = app.services.status.status() == ConnectionStatus::Ready;
        let has_no_shelves = home.error.is_some() && home.data.is_none();
        let has_no_library = !is_connected && catalog == CatalogStatus::Error;
        arrows.is_empty() && (has_no_shelves || has_no_library)
    }

    fn show_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let home = self.app.read(cx).home.snapshot();
        let Some(featured) = home.data.as_ref().and_then(first_arrow) else {
            return;
        };
        self.app
            .update(cx, |app, cx| app.name_art(Route::Home, featured, cx));
    }

    fn choose(
        &mut self,
        category: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.category = category;
        cx.notify();
    }
}

fn first_arrow(home: &Home) -> Option<NamedArt> {
    let first = home.shelves.iter().find_map(|shelf| shelf.arrows.first())?;
    Some(NamedArt::Shown(PageArt {
        namespace: first.namespace.clone(),
        banner: first.banner.clone(),
        icon: first.icon.clone(),
    }))
}

impl Render for HomeView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let model = self.model(cx);
        let body = match (self.is_unreachable(cx), model.empty) {
            (true, _) => parts::unreachable(self, cx),
            (false, true) => parts::empty(self, cx),
            (false, false) => parts::shelves(self, &model, window, cx),
        };
        page(SCREEN, &self.app, body, cx)
    }
}

#[cfg(test)]
mod tests;
