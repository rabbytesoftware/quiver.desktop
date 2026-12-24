mod parts;

use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Render, Window};
use quiver_state::domain::{CollectionListItem, ConnectionStatus};
use quiver_state::home::{build_home, HomeInput};
use quiver_state::queries::collection::fetch_followed_collections;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::queries::Query;
use quiver_state::store::CatalogStatus;
use quiver_ui::{ActiveQuiver, ScrollArea};

use crate::bridge::observe_store;
use crate::model::AppModel;
use crate::views::grid_page::{start_feed, Feed};
use crate::views::screen_probe;

pub struct HomeView {
    pub(super) app: Entity<AppModel>,
    pub(super) category: Option<String>,
    followed: Query<Vec<CollectionListItem>>,
    _followed_feed: Option<Feed>,
}

impl HomeView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        observe_store(cx, services.arrows.store());
        let home = app.read(cx).home.store().clone();
        observe_store(cx, &home);
        observe_store(cx, services.status.store());
        observe_store(cx, services.connections.store());
        let followed = Query::default();
        observe_store(cx, followed.store());
        let feed = if app.read(cx).demo {
            crate::demo::collections::seed_followed(&followed);
            None
        } else {
            Some(start_feed(
                &services,
                followed.clone(),
                followed_collections_key(),
                |api| async move { fetch_followed_collections(api.as_ref()).await },
            ))
        };
        Self {
            app,
            category: None,
            followed,
            _followed_feed: feed,
        }
    }
}

impl Render for HomeView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = cx.quiver().palette;
        let sidebar = self.app.read(cx).shell.sidebar_width as f32;
        let content = (f32::from(window.viewport_size().width) - sidebar - 64.).max(0.);
        let app = self.app.read(cx);
        let (catalog, arrows) = app.services.arrows.with_status();
        let home = app.home.snapshot();
        let followed = self.followed.snapshot();
        let connections = app.services.connections.snapshot();
        let connected = app.services.status.status() == ConnectionStatus::Ready;
        let model = build_home(&HomeInput {
            arrows: &arrows,
            collections: followed.data.as_deref().unwrap_or_default(),
            home: home.data.as_ref(),
            category: self.category.as_deref(),
            remote: app.remote_control,
            host_name: connections
                .active()
                .map_or("", |connection| connection.name.as_str()),
            catalog_loading: catalog == CatalogStatus::Loading,
            collections_loading: followed.data.is_none() && followed.error.is_none(),
            home_loading: home.loading && home.data.is_none(),
            show_self_components: app.show_self_components,
        });
        let failed = home.error.is_some() && home.data.is_none() && arrows.is_empty();
        let body = if failed || (!connected && arrows.is_empty() && catalog == CatalogStatus::Error)
        {
            parts::error_state(self, cx).into_any_element()
        } else if model.empty {
            parts::empty_state(self, cx).into_any_element()
        } else {
            parts::sections(self, &model, home.data.as_ref(), content, cx).into_any_element()
        };
        div()
            .id("home")
            .relative()
            .size_full()
            .bg(p.background)
            .child(
                ScrollArea::new("home.scroll")
                    .fade_color(p.background)
                    .child(
                        div()
                            .w_full()
                            .px(px(40.))
                            .pl(px(24.))
                            .pt(px(24.))
                            .pb(px(32.))
                            .child(body),
                    ),
            )
            .child(screen_probe("home"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::grid_page::testing::demo_app;
    use quiver_state::home::HomeSection;
    use quiver_state::settings::RemoteControl;

    #[gpui::test]
    fn home_previews_the_followed_collections(cx: &mut gpui::TestAppContext) {
        let app = demo_app(cx);
        let view = cx.new(|cx| HomeView::new(app, cx));
        let (sections, names, total) = view.read_with(cx, |v, _| {
            let followed = v.followed.snapshot().data.unwrap_or_default();
            let model = build_home(&HomeInput {
                arrows: &[],
                collections: &followed,
                home: None,
                category: None,
                remote: RemoteControl::default(),
                host_name: "",
                catalog_loading: false,
                collections_loading: false,
                home_loading: false,
                show_self_components: false,
            });
            let names: Vec<String> = model.collections.iter().map(|c| c.name.clone()).collect();
            (model.sections, names, model.collections.len())
        });
        assert!(sections.contains(&HomeSection::Collections));
        assert_eq!(names, ["Game Servers", "Monitoring Stack"]);
        assert_eq!(total, 2);
    }
}
