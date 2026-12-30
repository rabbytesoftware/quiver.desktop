mod parts;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{Context, Entity, Window};
use quiver_state::domain::{CollectionListItem, ConnectionStatus};
use quiver_state::home::{build_home, HomeInput, HomeModel, HomeSection};
use quiver_state::queries::Query;
use quiver_state::tile::TileInput;

use crate::bridge::{follow_store, observe_store};
use crate::model::{AppModel, Route};
use crate::views::collections;
use crate::views::grid_page::{page, Feed};
use crate::views::listing::follow_listing;
use crate::views::measured_banner::MeasuredBanner;

const SCREEN: &str = "home";

pub struct HomeView {
    app: Entity<AppModel>,
    category: Option<String>,
    followed: Query<Vec<CollectionListItem>>,
    model: Rc<HomeModel>,
    shelves: Vec<(HomeSection, Rc<[TileInput]>)>,
    banner: Entity<MeasuredBanner>,
    _followed_feeds: Option<[Feed; 2]>,
}

impl HomeView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        let (home, followed) = (app.read(cx).home.store().clone(), Query::default());
        follow_store(cx, &home, Self::refresh);
        follow_store(cx, followed.store(), Self::refresh);
        follow_store(cx, services.arrows.store(), Self::refresh);
        follow_store(cx, services.status.store(), Self::refresh);
        observe_store(cx, services.downloads.store());
        follow_listing(cx, &app, Self::refresh);
        let banner = cx.new(|_| MeasuredBanner::default());
        cx.observe(&banner, |_, _, cx| cx.notify()).detach();
        let followed_feeds = collections::follow(&app, &followed, cx);
        let mut view = Self {
            app,
            category: None,
            followed,
            model: Rc::default(),
            shelves: Vec::new(),
            banner,
            _followed_feeds: followed_feeds,
        };
        view.refresh(cx);
        view
    }

    fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let model = self.read(cx);
        if *self.model == model {
            return;
        }
        let translator = self.app.read(cx).translator;
        let filled = |section: &HomeSection| (*section, model.cards(*section, &translator).into());
        self.shelves = model.sections.iter().map(filled).collect();
        self.model = Rc::new(model);
        self.show_art(cx);
        cx.notify();
    }

    fn read(
        &self,
        cx: &Context<Self>,
    ) -> HomeModel {
        let app = self.app.read(cx);
        let (catalog, arrows) = app.services.arrows.with_status();
        let home = app.home.snapshot();
        let followed = self.followed.snapshot();
        let only_for = app.lists_only_for();
        build_home(&HomeInput {
            arrows: &arrows,
            collections: followed.data.as_deref().unwrap_or_default(),
            home: home.data.as_ref(),
            category: self.category.as_deref(),
            catalog,
            is_connected: app.services.status.status() == ConnectionStatus::Ready,
            home_failed: home.error.is_some(),
            collections_loading: followed.data.is_none() && followed.error.is_none(),
            show_self_components: app.show_self_components,
            only_for: only_for.as_deref(),
        })
    }

    fn show_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let hero = self.model.popular.hero.as_ref();
        let banner = hero.and_then(|hero| TileInput::from_listed(hero).banner);
        self.banner
            .update(cx, |shown, cx| shown.follow(banner.as_deref(), cx));
        if let Some(art) = self.model.art() {
            self.app
                .update(cx, |app, cx| app.name_art(Route::Home, art, cx));
        }
    }

    fn choose(
        &mut self,
        category: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.category = category;
        self.refresh(cx);
        cx.notify();
    }
}

impl Render for HomeView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let body = match (self.model.is_unreachable, self.model.empty) {
            (true, _) => parts::unreachable(self, cx),
            (false, true) => parts::empty(self, cx),
            (false, false) => parts::shelves(self, window, cx),
        };
        page(SCREEN, &self.app, body, cx)
    }
}

#[cfg(test)]
mod art_tests;
#[cfg(test)]
mod tests;
