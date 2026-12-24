use gpui::prelude::*;
use gpui::{div, Context, Div, Entity, Window};
use quiver_state::i18n::en::{home, search};
use quiver_state::library::{LibraryFilter, LibraryModel};
use quiver_state::store::CatalogStatus;
use quiver_state::tile::TileInput;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Button, Chip};

use crate::bridge::observe_store;
use crate::model::{AppModel, Route};
use crate::views::grid_page::{
    below_the_header, chip_row, notice, page, page_header, skeleton, unreachable_core,
};
use crate::views::tiles::card_grid;

const SCREEN: &str = "library";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 8;

pub struct LibraryView {
    app: Entity<AppModel>,
    filter: LibraryFilter,
}

impl LibraryView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        observe_store(cx, services.arrows.store());
        observe_store(cx, services.host.store());
        Self {
            app,
            filter: LibraryFilter::default(),
        }
    }

    fn choose(
        &mut self,
        filter: LibraryFilter,
        cx: &mut Context<Self>,
    ) {
        self.filter = filter;
        cx.notify();
    }

    fn chips(
        &self,
        model: &LibraryModel,
        cx: &Context<Self>,
    ) -> Div {
        let app = self.app.read(cx);
        chip_row(model.counts.map(|(filter, count)| {
            Chip::new(chip_id(filter), app.t(filter.label()))
                .count(count)
                .selected(filter == self.filter)
                .on_click(cx.listener(move |view, _, _, cx| view.choose(filter, cx)))
        }))
    }

    fn shown(
        &self,
        model: &LibraryModel,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let chips = self.chips(model, cx);
        if model.shown.is_empty() {
            let nothing = self.app.read(cx).t(search::NARROW_EMPTY);
            return chips_above(chips, notice("library.filtered-empty", nothing, None));
        }
        let cards = model
            .shown
            .iter()
            .map(TileInput::from_arrow_entry)
            .collect();
        let grid = card_grid(SCREEN, cards, COLUMNS, &self.app, window, cx);
        chips_above(chips, below_the_header(grid))
    }

    fn empty(
        &self,
        cx: &Context<Self>,
    ) -> Div {
        let model = self.app.read(cx);
        let (words, search) = (model.t(home::EMPTY_TITLE), model.t(home::EMPTY_CTA));
        let app = self.app.clone();
        let action = Button::new("library.empty.search")
            .label(search.clone())
            .child(probe(
                "library.empty.search",
                Kind::Button,
                search,
                true,
                "",
            ))
            .on_click(move |_, _, cx| {
                let query = String::new();
                app.update(cx, |model, cx| model.navigate(Route::Search { query }, cx));
            });
        notice("library.empty", words, Some(action))
    }
}

fn chips_above(
    chips: Div,
    below: Div,
) -> Div {
    div().child(chips).child(below)
}

fn chip_id(filter: LibraryFilter) -> &'static str {
    match filter {
        LibraryFilter::All => "library.filter.all",
        LibraryFilter::Running => "library.filter.running",
        LibraryFilter::Updates => "library.filter.updates",
    }
}

impl Render for LibraryView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.read(cx);
        let title = app.t(home::LIBRARY);
        let services = app.services.clone();
        let (catalog, arrows) = services.arrows.with_status();
        let model = LibraryModel::of(&arrows, app.show_self_components, self.filter);
        let body = match (arrows.is_empty(), catalog, model.is_empty) {
            (true, CatalogStatus::Loading, _) => below_the_header(skeleton(
                SCREEN,
                PLACEHOLDERS,
                COLUMNS,
                &self.app,
                window,
                cx,
            )),
            (true, CatalogStatus::Error, _) => unreachable_core(SCREEN, &self.app, cx, move || {
                services.arrows.refresh_catalog();
            }),
            (_, _, true) => self.empty(cx),
            _ => self.shown(&model, window, cx),
        };
        let header = page_header(SCREEN, title, &self.app, cx);
        page(SCREEN, &self.app, header.child(body), cx)
    }
}

#[cfg(test)]
mod tests;
