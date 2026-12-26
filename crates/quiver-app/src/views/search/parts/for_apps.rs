use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, KeyDownEvent, SharedString, Window};
use quiver_state::i18n::en::search as text;
use quiver_state::search::AppFor;
use quiver_state::tile::TileInput;
use quiver_ui::{FilterRow, SearchInput};

use super::filters::nothing;
use crate::model::Route;
use crate::views::search::SearchView;
use crate::views::tiles;

const FIELD_BELOW: f32 = 4.0;

impl SearchView {
    pub(in crate::views::search) fn open_first_app(
        &self,
        cx: &mut Context<Self>,
    ) {
        if let Some(first) = self.apps.apps.first() {
            self.open_extensions(first, cx);
        }
    }

    pub(in crate::views::search) fn name_app_field(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let words = self.apps.placeholder(&self.app.read(cx).translator);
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
    cx: &Context<SearchView>,
) -> Div {
    let field = SearchInput::new("search.for", &view.app_filter)
        .on_page()
        .probes("search.for.field", "search.for.clear");
    let nothing = view
        .apps
        .apps
        .is_empty()
        .then(|| nothing(text::NO_APPS, view, cx));
    let rows: Vec<FilterRow> = view.apps.apps.iter().map(|app| row(app, cx)).collect();
    let typed = view.app_filter.clone();
    let keys = move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| match event
        .keystroke
        .key
        .as_str()
    {
        "escape" => typed.update(cx, |field, cx| field.set_value("", window, cx)),
        "enter" => cx.stop_propagation(),
        _ => {}
    };
    div()
        .child(
            div()
                .mb(px(FIELD_BELOW))
                .capture_key_down(keys)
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
    let icon = tiles::icon_of(&card);
    let id = SharedString::from(format!("search.for.{}", app.namespace));
    let opened = parent.clone();
    let open = cx.listener(move |view: &mut SearchView, _, _, cx| {
        view.open_extensions(&opened, cx);
    });
    FilterRow::new(id, app.name.clone(), parent.matches, open)
        .picture(icon.size(FilterRow::PICTURE))
        .dim(parent.is_dim())
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext, VisualTestContext};
    use quiver_state::search::SearchPath;

    use crate::model::{AppModel, Route};
    use crate::views::search::tests::show;
    use crate::views::showing::{app_of_the_boards, click};

    const FIRST_APP: &str = "search.for.github.com/rabbyte/minecraft";

    fn parent_on_the_page(
        app: &Entity<AppModel>,
        window: &VisualTestContext,
    ) -> Option<String> {
        app.read_with(window, |app, _| match app.route() {
            Route::Extensions { app, .. } => Some(app.namespace.clone()),
            _ => None,
        })
    }

    #[gpui::test]
    async fn a_row_under_for_opens_the_extensions_of_its_app(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx).await;
        let (_, window) = show(&app, SearchPath::everything("minecraft"), cx);
        click(window, FIRST_APP);
        let opened = parent_on_the_page(&app, window);
        assert_eq!(opened.as_deref(), Some("github.com/rabbyte/minecraft"));
    }

    #[gpui::test]
    async fn enter_opens_the_first_app_of_the_field_and_escape_empties_it(cx: &mut TestAppContext) {
        let app = app_of_the_boards(cx).await;
        let (view, window) = show(&app, SearchPath::everything("server"), cx);
        let field = view.read_with(window, |view, _| view.app_filter.clone());
        window.update(|window, cx| field.update(cx, |field, cx| field.focus(window, cx)));
        window.simulate_input("mine");
        window.run_until_parked();
        let named = |window: &VisualTestContext| {
            view.read_with(window, |view, _| view.apps.apps[0].app.name.clone())
        };
        assert_eq!(named(window), "Minecraft Server");
        window.simulate_keystrokes("escape");
        let typed = field.read_with(window, |field, _| field.value().to_string());
        assert_eq!(typed, "");
        window.simulate_input("mine");
        window.simulate_keystrokes("enter");
        window.run_until_parked();
        let opened = parent_on_the_page(&app, window);
        assert_eq!(opened.as_deref(), Some("github.com/rabbyte/minecraft"));
    }
}
