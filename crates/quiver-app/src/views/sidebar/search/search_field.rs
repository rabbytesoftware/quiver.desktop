use gpui::prelude::*;
use gpui::{Context, Entity, Subscription, Task, Window};
use quiver_state::search::SearchPath;
use quiver_state::sidebar::Overview;
use quiver_ui::InputState;

use crate::model::{AppModel, Route};
use crate::views::sidebar::Sidebar;

pub(in crate::views::sidebar) struct SearchField {
    pub(super) path: SearchPath,
    pub(super) input: Entity<InputState>,
    pub(super) waiting: Option<Task<()>>,
    shown: Route,
    overview: Overview,
    _typing: Subscription,
}

impl SearchField {
    pub(in crate::views::sidebar) fn new(
        app: &Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Sidebar>,
    ) -> Self {
        let app = app.read(cx);
        let overview = app.overview;
        let path = path_at(app.route(), &SearchPath::default());
        let hint = path.placeholder().map(|key| app.t(key));
        let words = path.words.clone();
        let shown = app.route().clone();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(hint.unwrap_or_default())
                .default_value(words)
        });
        let typing = cx.subscribe_in(&input, window, Sidebar::hear_search);
        Self {
            path,
            input,
            waiting: None,
            shown,
            overview,
            _typing: typing,
        }
    }

    pub(super) fn turned_to(
        &mut self,
        overview: Overview,
    ) -> Option<Overview> {
        let before = std::mem::replace(&mut self.overview, overview);
        (before != overview).then_some(overview)
    }

    pub(super) fn is_left_behind_by(
        &mut self,
        route: &Route,
    ) -> bool {
        if self.shown == *route {
            return false;
        }
        self.shown = route.clone();
        true
    }
}

pub(super) fn path_at(
    route: &Route,
    before: &SearchPath,
) -> SearchPath {
    match route {
        Route::Search { query } => SearchPath::everything(query),
        Route::Extensions { app, words } => SearchPath::in_app(app.clone(), words),
        _ => before.on_another_page(),
    }
}
