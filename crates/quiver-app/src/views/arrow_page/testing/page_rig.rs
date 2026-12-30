use gpui::prelude::*;
use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::core_api::FakeCoreApi;
use quiver_state::saved_settings::in_memory_settings;
use quiver_state::shell::{SidebarPresence, SIDEBAR_DEFAULT};
use serde_json::Value;

use super::page_and_modals::PageAndModals;
use super::{app_with, is_read, only_for_windows};
use crate::model::{AppModel, Route};
use crate::views::arrow_page::shown_arrow::ShownArrow;
use crate::views::arrow_page::ArrowPageView;
use crate::views::refused::tell_refusals_here;
use crate::views::starting::testing::GAME;

const WINDOW: f32 = 1440.0;
const TALL: f32 = 3200.0;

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

    pub fn in_a_window_of(
        &mut self,
        width: f32,
    ) {
        let beside_the_sidebar = width - SIDEBAR_DEFAULT as f32;
        let page = size(px(beside_the_sidebar), px(TALL));
        self.window.simulate_resize(page);
        self.window.run_until_parked();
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
        app.shell.sidebar = SidebarPresence::Hidden;
        app.navigate(Route::arrow(namespace.clone()), cx);
    });
    let mut kept = None;
    let (_, window) = cx.add_window_view(|window, cx| {
        let page = cx.new(|cx| ArrowPageView::new(shown.clone(), namespace, window, cx));
        kept = Some(page.clone());
        tell_refusals_here(&shown, window, cx);
        let whole = cx.new(|_| PageAndModals { app: shown, page });
        Root::new(whole, window, cx)
    });
    let mut rig = PageRig {
        app,
        core,
        page: kept.unwrap(),
        window,
    };
    rig.in_a_window_of(WINDOW);
    rig
}

pub async fn page_for_windows<'a>(
    rows: &[(&str, Option<&str>)],
    extra: Value,
    cx: &'a mut TestAppContext,
) -> PageRig<'a> {
    let (app, core) = app_with(in_memory_settings(), rows, extra, cx).await;
    only_for_windows(&core, GAME);
    let rig = page_of(app, core, GAME, cx);
    is_read(&rig.arrow(), rig.window).await;
    rig.window.run_until_parked();
    rig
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
