use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, Context, Div, Entity, Window};
use quiver_state::i18n::en::{design, recommended as text};
use quiver_state::page_state::PageState;
use quiver_state::queries::keys::home_key;
use quiver_state::recommended::{build_recommended, RecommendedInput, RecommendedModel};
use quiver_state::tile::TileInput;

use crate::bridge::{follow_store, observe_store};
use crate::model::AppModel;
use crate::views::grid_page::{
    below_the_header, below_the_way_back, failed_read, notice, page, page_header, placeholder_tags,
    placeholders, tag_chips,
};
use crate::views::listing::follow_listing;
use crate::views::tiles::Cards;

const SCREEN: &str = "recommended";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 8;

pub struct RecommendedView {
    app: Entity<AppModel>,
    category: Option<String>,
    model: Rc<RecommendedModel>,
}

impl RecommendedView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let home = app.read(cx).home.store().clone();
        follow_store(cx, &home, Self::refresh);
        let services = app.read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::refresh);
        observe_store(cx, services.downloads.store());
        follow_listing(cx, &app, Self::refresh);
        let mut view = Self {
            app,
            category: None,
            model: Rc::default(),
        };
        view.refresh(cx);
        view
    }

    fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let read = app.home.snapshot();
        let model = build_recommended(&RecommendedInput {
            home: read.data.as_ref(),
            has_failed: read.error.is_some(),
            library: &app.services.arrows.entries(),
            category: self.category.as_deref(),
            only_for: app.lists_only_for().as_deref(),
        });
        if *self.model != model {
            self.model = Rc::new(model);
            cx.notify();
        }
    }

    fn failed(
        &self,
        cx: &Context<Self>,
    ) -> Div {
        let failed = failed_read(SCREEN, home_key(), &self.app, cx);
        below_the_way_back(SCREEN, failed, &self.app, cx)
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

    fn shown(
        &self,
        cx: &Context<Self>,
    ) -> Div {
        let model = self.model.clone();
        let (view, all) = (cx.entity(), self.app.read(cx).t(design::POPULAR_ALL));
        let chosen = self.category.as_deref();
        let chips = tag_chips(SCREEN, all, &model.categories, chosen, move |tag, cx| {
            view.update(cx, |view, cx| view.choose(tag, cx));
        });
        let cards = Cards {
            screen: SCREEN,
            count: model.arrows.len(),
            columns: COLUMNS,
            has_heading: false,
        };
        let grid = cards.grid(&self.app, move |index| {
            TileInput::from_listed(&model.arrows[index])
        });
        div().child(chips).child(below_the_header(grid))
    }
}

impl Render for RecommendedView {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.read(cx);
        let title = app.t(design::POPULAR_TITLE);
        let body = match self.model.state {
            PageState::Failed => return page(SCREEN, &self.app, self.failed(cx), cx),
            PageState::Loading => {
                div()
                    .child(placeholder_tags())
                    .child(below_the_header(placeholders(
                        SCREEN,
                        PLACEHOLDERS,
                        COLUMNS,
                    )))
            }
            PageState::Empty => notice("recommended.empty", app.t(text::EMPTY), None),
            PageState::Shown => self.shown(cx),
        };
        let header = page_header(SCREEN, title, &self.app, cx);
        page(SCREEN, &self.app, header.child(body), cx)
    }
}

#[cfg(test)]
mod tests;
