use gpui::{AnyView, AppContext, Context, Entity, Window};
use quiver_state::search::SearchPath;

use super::AppShell;
use crate::model::{AppModel, Route};
use crate::views::arrow_page::ArrowPageView;
use crate::views::collection::CollectionView;
use crate::views::collections::CollectionsView;
use crate::views::downloads::DownloadsView;
use crate::views::first_launch::FirstLaunchView;
use crate::views::home::HomeView;
use crate::views::library::LibraryView;
use crate::views::recommended::RecommendedView;
use crate::views::search::SearchView;
use crate::views::settings::SettingsView;

pub(super) fn page_for(
    route: &Route,
    app: &Entity<AppModel>,
    window: &mut Window,
    cx: &mut Context<AppShell>,
) -> AnyView {
    match route {
        Route::Home => cx.new(|cx| HomeView::new(app.clone(), cx)).into(),
        Route::FirstLaunch => cx.new(|_| FirstLaunchView::new(app.clone())).into(),
        Route::Arrow { namespace } => cx
            .new(|cx| ArrowPageView::new(app.clone(), namespace.clone(), window, cx))
            .into(),
        Route::Recommended => cx.new(|cx| RecommendedView::new(app.clone(), cx)).into(),
        Route::Search { query } => {
            let path = SearchPath::everything(query);
            cx.new(|cx| SearchView::new(app.clone(), path, window, cx))
                .into()
        }
        Route::Extensions { app: parent, words } => {
            let path = SearchPath::in_app(parent.clone(), words);
            cx.new(|cx| SearchView::new(app.clone(), path, window, cx))
                .into()
        }
        Route::Downloads => cx
            .new(|cx| DownloadsView::new(app.clone(), window, cx))
            .into(),
        Route::Library => cx.new(|cx| LibraryView::new(app.clone(), cx)).into(),
        Route::Collections => cx.new(|cx| CollectionsView::new(app.clone(), cx)).into(),
        Route::Collection { id } => cx
            .new(|cx| CollectionView::new(app.clone(), id.clone(), cx))
            .into(),
        Route::Settings { .. } => cx
            .new(|cx| SettingsView::new(app.clone(), window, cx))
            .into(),
    }
}
