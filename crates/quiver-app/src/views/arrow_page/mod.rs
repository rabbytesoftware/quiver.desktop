use gpui::prelude::*;
use gpui::{div, AnyElement, App, Context, Entity, IntoElement, Render, Window};
use quiver_state::namespace::bare_namespace;

use crate::bridge::observe_store;
use crate::demo::screens::APP_NAMESPACE;
use crate::model::AppModel;
use crate::views::arrow_app::ArrowAppView;
use crate::views::arrow_details::ArrowDetailsView;

pub struct ArrowPageView {
    app: Entity<AppModel>,
    namespace: String,
    details: Entity<ArrowDetailsView>,
    app_view: Option<Entity<ArrowAppView>>,
}

impl ArrowPageView {
    pub fn new(
        app: Entity<AppModel>,
        namespace: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        observe_store(cx, services.arrows.store());
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        let details = cx.new(|cx| ArrowDetailsView::new(app.clone(), namespace.clone(), cx));
        Self {
            app,
            namespace,
            details,
            app_view: None,
        }
    }

    fn shows_its_interface(
        &self,
        cx: &App,
    ) -> bool {
        let model = self.app.read(cx);
        if model.demo {
            return self.namespace == APP_NAMESPACE;
        }
        let services = &model.services;
        let entries = services.arrows.entries();
        let bare = bare_namespace(&self.namespace);
        let Some(entry) = entries
            .iter()
            .find(|entry| bare_namespace(&entry.namespace) == bare)
        else {
            return false;
        };
        let run = entry.active_run.as_ref();
        let is_in_its_window = model.hosting.holds(&services.host.id(), &entry.namespace);
        run.is_some_and(|run| run.surface.is_some()) && !is_in_its_window
    }
}

impl Render for ArrowPageView {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().size_full().child(self.page(cx))
    }
}

impl ArrowPageView {
    fn page(
        &mut self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.shows_its_interface(cx) {
            self.app_view = None;
            return self.details.clone().into_any_element();
        }
        let (app, namespace) = (self.app.clone(), self.namespace.clone());
        let details = self.details.clone();
        self.app_view
            .get_or_insert_with(|| cx.new(|cx| ArrowAppView::new(app, namespace, details, cx)))
            .clone()
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::arrow_details::banner::Action;
    use quiver_state::arrow_details::invoke::StartRequest;
    use quiver_state::domain::{ActiveRun, ArrowState, ArrowSurface, RuntimeUpdate, SurfaceMode};
    use quiver_state::persistence::ArrowCatalogRecord;

    use super::*;
    use crate::views::starting::testing::{core_app, GAME};

    fn run_the_game(model: &AppModel) {
        let arrows = &model.services.arrows;
        arrows.set_catalog(&[ArrowCatalogRecord {
            namespace: GAME.into(),
            ..ArrowCatalogRecord::default()
        }]);
        arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state: ArrowState::Running,
            active_run: Some(ActiveRun {
                surface: Some(ArrowSurface {
                    mode: SurfaceMode::Listen,
                    path: "/".into(),
                    ready: true,
                }),
                ..ActiveRun::default()
            }),
            ..RuntimeUpdate::default()
        });
    }

    #[gpui::test]
    fn an_arrow_with_a_window_of_its_own_isnt_shown_in_the_page_too(cx: &mut TestAppContext) {
        let (app, _) = core_app(cx);
        app.update(cx, |model, _| {
            model.demo = false;
            run_the_game(model);
        });
        let shown = app.clone();
        let page = cx.new(|cx| ArrowPageView::new(shown, bare_namespace(GAME).into(), cx));
        assert!(page.read_with(cx, |page, cx| page.shows_its_interface(cx)));

        app.update(cx, |model, _| {
            let start = StartRequest::new("local", GAME, Action::Start);
            model.hosting.start_asked(&start, None);
        });
        assert!(!page.read_with(cx, |page, cx| page.shows_its_interface(cx)));
    }
}
