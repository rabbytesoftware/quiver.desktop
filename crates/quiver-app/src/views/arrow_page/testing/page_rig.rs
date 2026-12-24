use gpui::prelude::*;
use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::core_api::FakeCoreApi;
use quiver_state::saved_settings::in_memory_settings;
use serde_json::Value;

use super::{app_with, is_read};
use crate::model::{AppModel, Route};
use crate::views::arrow_page::shown_arrow::ShownArrow;
use crate::views::arrow_page::ArrowPageView;
use crate::views::starting::testing::GAME;

const WINDOW: (f32, f32) = (1440.0, 3200.0);

pub struct PageRig<'a> {
    pub app: Entity<AppModel>,
    pub core: FakeCoreApi,
    pub page: Entity<ArrowPageView>,
    pub window: &'a mut VisualTestContext,
}

impl PageRig<'_> {
    pub fn arrow(&self) -> Entity<ShownArrow> {
        self.page
            .read_with(self.window, |page, _| page.arrow.clone())
    }

    pub fn shown(&self) -> ArrowPage {
        let arrow = self.arrow();
        arrow.read_with(self.window, |arrow, _| arrow.page().cloned().unwrap())
    }
}

pub fn page_of<'a>(
    app: Entity<AppModel>,
    core: FakeCoreApi,
    namespace: &str,
    cx: &'a mut TestAppContext,
) -> PageRig<'a> {
    let (shown, namespace) = (app.clone(), namespace.to_owned());
    app.update(cx, |app, cx| {
        app.navigate(Route::arrow(namespace.clone()), cx)
    });
    let mut kept = None;
    let (_, window) = cx.add_window_view(|window, cx| {
        let page = cx.new(|cx| ArrowPageView::new(shown, namespace, window, cx));
        kept = Some(page.clone());
        Root::new(page, window, cx)
    });
    window.simulate_resize(size(px(WINDOW.0), px(WINDOW.1)));
    window.run_until_parked();
    PageRig {
        app,
        core,
        page: kept.unwrap(),
        window,
    }
}

pub async fn page_shown<'a>(
    rows: &[(&str, Option<&str>)],
    extra: Value,
    cx: &'a mut TestAppContext,
) -> PageRig<'a> {
    let (app, core) = app_with(in_memory_settings(), rows, extra, cx).await;
    let rig = page_of(app, core, GAME, cx);
    is_read(&rig.arrow(), rig.window).await;
    rig.window.run_until_parked();
    rig
}
