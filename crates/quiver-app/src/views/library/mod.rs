use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, Context, Div, Entity, Window};
use quiver_state::i18n::en::{home, search};
use quiver_state::library::{LibraryFilter, LibraryModel};
use quiver_state::page_state::PageState;
use quiver_state::tile::TileInput;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Button, Chip};

use crate::bridge::{follow_store, observe_store};
use crate::model::{AppModel, Route};
use crate::views::grid_page::{
    below_the_header, below_the_way_back, chip_row, failed, notice, page, page_header,
    placeholder_chips, placeholders,
};
use crate::views::tiles::Cards;

const SCREEN: &str = "library";
const COLUMNS: usize = 4;
const PLACEHOLDERS: usize = 8;
const CHIP_WIDTHS: [f32; 3] = [58.0, 84.0, 85.0];

pub struct LibraryView {
    app: Entity<AppModel>,
    filter: LibraryFilter,
    model: Rc<LibraryModel>,
}

impl LibraryView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::refresh);
        observe_store(cx, services.downloads.store());
        observe_store(cx, services.host.store());
        let mut view = Self {
            app,
            filter: LibraryFilter::default(),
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
        let (catalog, arrows) = app.services.arrows.with_status();
        let model = LibraryModel::of(&arrows, catalog, app.show_self_components, self.filter);
        if *self.model != model {
            self.model = Rc::new(model);
            cx.notify();
        }
    }

    fn failed(
        &self,
        cx: &Context<Self>,
    ) -> Div {
        let arrows = self.app.read(cx).services.arrows.clone();
        let failed = failed(SCREEN, &self.app, cx, move || arrows.refresh_catalog());
        below_the_way_back(SCREEN, failed, &self.app, cx)
    }

    fn choose(
        &mut self,
        filter: LibraryFilter,
        cx: &mut Context<Self>,
    ) {
        self.filter = filter;
        self.refresh(cx);
        cx.notify();
    }

    fn chips(
        &self,
        cx: &Context<Self>,
    ) -> Div {
        let app = self.app.read(cx);
        chip_row(self.model.counts.map(|(filter, count)| {
            Chip::new(chip_id(filter), app.t(filter.label()))
                .count(count)
                .selected(filter == self.filter)
                .on_click(cx.listener(move |view, _, _, cx| view.choose(filter, cx)))
        }))
    }

    fn shown(
        &self,
        cx: &Context<Self>,
    ) -> Div {
        let chips = self.chips(cx);
        if self.model.shown.is_empty() {
            let nothing = self.app.read(cx).t(search::NARROW_EMPTY);
            return chips_above(chips, notice("library.filtered-empty", nothing, None));
        }
        let model = self.model.clone();
        let cards = Cards {
            screen: SCREEN,
            count: model.shown.len(),
            columns: COLUMNS,
            has_heading: false,
        };
        let grid = cards.grid(&self.app, move |index| {
            TileInput::from_arrow_entry(&model.shown[index])
        });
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
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.read(cx);
        let title = app.t(home::LIBRARY);
        let body = match self.model.state {
            PageState::Failed => return page(SCREEN, &self.app, self.failed(cx), cx),
            PageState::Loading => chips_above(
                placeholder_chips(&CHIP_WIDTHS),
                below_the_header(placeholders(SCREEN, PLACEHOLDERS, COLUMNS)),
            ),
            PageState::Empty => self.empty(cx),
            PageState::Shown => self.shown(cx),
        };
        let header = page_header(SCREEN, title, &self.app, cx);
        page(SCREEN, &self.app, header.child(body), cx)
    }
}

#[cfg(test)]
mod tests;
