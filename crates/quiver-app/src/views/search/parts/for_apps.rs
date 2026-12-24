use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, KeyDownEvent, SharedString, Window};
use quiver_state::i18n::en::search as text;
use quiver_state::search::{apps_for, AppFor, AppsForInput, ForGroup, ResultsModel};
use quiver_state::tile::{build_tile, TileInput};
use quiver_ui::{FilterRow, SearchInput};

use super::filters::nothing;
use crate::model::Route;
use crate::views::search::SearchView;
use crate::views::tiles;

const FIELD_BELOW: f32 = 4.0;

impl SearchView {
    fn apps(
        &self,
        model: &ResultsModel,
        cx: &Context<Self>,
    ) -> ForGroup {
        apps_for(&AppsForInput {
            answer: &model.answer,
            library: &self.app.read(cx).services.arrows.entries(),
            words: &self.path.words,
            filter: self.app_filter.read(cx).value().as_ref(),
        })
    }

    pub(in crate::views::search) fn open_first_app(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let model = self.results(cx);
        if let Some(first) = self.apps(&model, cx).apps.first() {
            self.open_extensions(first, cx);
        }
    }

    pub(in crate::views::search) fn name_app_field(
        &mut self,
        model: &ResultsModel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let group = self.apps(model, cx);
        let words = group.placeholder(&self.app.read(cx).translator);
        if words == self.app_field_words {
            return;
        }
        self.app_field_words.clone_from(&words);
        self.app_filter
            .update(cx, |field, cx| field.set_placeholder(words, window, cx));
    }

    fn open_extensions(
        &self,
        parent: &AppFor,
        cx: &mut Context<Self>,
    ) {
        let page = Route::results(parent.opens(&self.path.words));
        self.app.update(cx, |app, cx| app.navigate(page, cx));
    }
}

pub(super) fn for_apps(
    view: &SearchView,
    model: &ResultsModel,
    cx: &mut Context<SearchView>,
) -> Div {
    let group = view.apps(model, cx);
    let field = SearchInput::new("search.for", &view.app_filter)
        .on_page()
        .probes("search.for.field", "search.for.clear");
    let nothing = group
        .apps
        .is_empty()
        .then(|| nothing(text::NO_APPS, view, cx));
    let rows: Vec<FilterRow> = group.apps.iter().map(|app| row(app, cx)).collect();
    let typed = view.app_filter.clone();
    let clear = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
        if event.keystroke.key == "escape" {
            typed.update(cx, |field, cx| field.set_value("", window, cx));
        }
    };
    div()
        .child(
            div()
                .mb(px(FIELD_BELOW))
                .capture_key_down(clear)
                .child(field),
        )
        .children(rows)
        .children(nothing)
}

fn row(
    parent: &AppFor,
    cx: &Context<SearchView>,
) -> FilterRow {
    let app = &parent.app;
    let card = TileInput {
        icon: app.icon.clone(),
        ..TileInput::arrow(&app.namespace, &app.name)
    };
    let icon = tiles::art(&build_tile(&card)).arrow_icon();
    let id = SharedString::from(format!("search.for.{}", app.namespace));
    let opened = parent.clone();
    let open = cx.listener(move |view: &mut SearchView, _, _, cx| {
        view.open_extensions(&opened, cx);
    });
    FilterRow::new(id, app.name.clone(), parent.matches, open)
        .picture(icon.size(FilterRow::PICTURE))
        .dim(parent.is_dim())
}
