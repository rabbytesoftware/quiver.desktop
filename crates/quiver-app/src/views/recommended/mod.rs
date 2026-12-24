use gpui::prelude::*;
use gpui::{div, Context, Div, Entity, SharedString, Window};
use quiver_state::i18n::en::{design, recommended as text};
use quiver_state::queries::keys::home_key;
use quiver_state::recommended::{build_recommended, RecommendedModel};
use quiver_state::tile::TileInput;
use quiver_ui::Chip;

use crate::bridge::observe_store;
use crate::model::AppModel;
use crate::views::grid_page::{
    below_the_header, chip_row, error_state, notice, page, page_header, skeleton,
};
use crate::views::tiles::card_grid;

const SCREEN: &str = "recommended";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 8;

pub struct RecommendedView {
    app: Entity<AppModel>,
    category: Option<String>,
}

impl RecommendedView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let home = app.read(cx).home.store().clone();
        observe_store(cx, &home);
        let services = app.read(cx).services.clone();
        observe_store(cx, services.arrows.store());
        observe_store(cx, services.host.store());
        Self {
            app,
            category: None,
        }
    }

    fn choose(
        &mut self,
        category: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.category = category;
        cx.notify();
    }

    fn chips(
        &self,
        categories: &[String],
        cx: &Context<Self>,
    ) -> Div {
        let chosen = self.category.as_deref();
        let all = self.app.read(cx).t(design::POPULAR_ALL);
        let first = Chip::new("recommended.chip.all", all)
            .selected(chosen.is_none())
            .on_click(cx.listener(|view, _, _, cx| view.choose(None, cx)));
        let tags = categories.iter().map(|tag| {
            let wanted = tag.clone();
            let id = SharedString::from(format!("recommended.chip.{tag}"));
            Chip::new(id, tag.clone())
                .selected(chosen == Some(tag.as_str()))
                .on_click(cx.listener(move |view, _, _, cx| view.choose(Some(wanted.clone()), cx)))
        });
        chip_row([first].into_iter().chain(tags))
    }

    fn shown(
        &self,
        model: &RecommendedModel,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let cards = model.arrows.iter().map(TileInput::from_listed).collect();
        let grid = card_grid(SCREEN, cards, COLUMNS, &self.app, window, cx);
        div()
            .child(self.chips(&model.categories, cx))
            .child(below_the_header(grid))
    }
}

impl Render for RecommendedView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.read(cx);
        let read = app.home.snapshot();
        let library = app.services.arrows.entries();
        let model = build_recommended(read.data.as_ref(), &library, self.category.as_deref());
        let title = app.t(design::POPULAR_TITLE);
        let is_waiting = model.show_skeleton || (read.data.is_none() && read.error.is_none());
        let has_failed = read.data.is_none() && read.error.is_some();
        let body = match (has_failed, is_waiting, model.total) {
            (true, ..) => error_state(SCREEN, home_key(), &self.app, cx),
            (_, true, _) => below_the_header(skeleton(
                SCREEN,
                PLACEHOLDERS,
                COLUMNS,
                &self.app,
                window,
                cx,
            )),
            (_, _, 0) => notice("recommended.empty", app.t(text::EMPTY), None),
            _ => self.shown(&model, window, cx),
        };
        let header = page_header(SCREEN, title, &self.app, cx);
        page(SCREEN, &self.app, header.child(body), cx)
    }
}

#[cfg(test)]
mod tests;
