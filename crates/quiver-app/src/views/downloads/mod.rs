mod asking;
mod carried_job;
mod dragging;
mod parts;
mod system_clock;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Task, Window};
use quiver_core_client::NewRoute;
use quiver_state::downloads::{downloads_page, Clock, DownloadsPage, DropTarget};
use quiver_state::i18n::en::nav;
use quiver_ui::PageHeader;

use self::system_clock::system_clock;
use crate::bridge::follow_store;
use crate::model::{AppModel, Route};
use crate::views::grid_page::page_no_wider_than;
use crate::views::measured_banner::MeasuredBanner;

const SCREEN: &str = "downloads";
const WIDEST: f32 = 1100.0;
const BELOW_THE_TITLE: f32 = 22.0;

pub struct DownloadsView {
    app: Entity<AppModel>,
    page: Rc<DownloadsPage>,
    over: Option<DropTarget>,
    banner: Entity<MeasuredBanner>,
    clock: Clock,
    _next_day: Task<()>,
}

impl DownloadsView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        follow_store(cx, services.downloads.store(), Self::refresh);
        follow_store(cx, services.arrows.store(), Self::refresh);
        follow_store(cx, services.host.store(), Self::refresh);
        let banner = cx.new(|_| MeasuredBanner::default());
        cx.observe(&banner, |_, _, cx| cx.notify()).detach();
        let mut view = Self {
            app,
            page: Rc::default(),
            over: None,
            banner,
            clock: system_clock(),
            _next_day: Self::follow_the_days(cx),
        };
        view.refresh(cx);
        view
    }

    fn follow_the_days(cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |view, cx| loop {
            let wait = system_clock().until_tomorrow();
            cx.background_executor().timer(wait).await;
            if view.update(cx, Self::start_the_day).is_err() {
                return;
            }
        })
    }

    fn start_the_day(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.clock = system_clock();
        cx.notify();
    }

    fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let services = self.app.read(cx).services.clone();
        if !services.host.supports(NewRoute::Downloads) {
            return self.leave(cx);
        }
        let downloads = services.downloads.of(&services.host.id());
        let page = downloads_page(&downloads, |namespace| services.arrows.entry(namespace));
        let art = page.art();
        self.app
            .update(cx, |app, cx| app.name_art(Route::Downloads, art, cx));
        if *self.page == page {
            return;
        }
        self.page = Rc::new(page);
        let banner = self.page.current.as_ref();
        let banner = banner.and_then(|card| card.tile.banner.as_deref());
        self.banner.update(cx, |shown, cx| shown.follow(banner, cx));
        cx.notify();
    }

    fn leave(
        &self,
        cx: &mut Context<Self>,
    ) {
        self.app.update(cx, |app, cx| {
            if *app.route() == Route::Downloads {
                app.replace(Route::Home, cx);
            }
        });
    }
}

impl Render for DownloadsView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let page = self.page.clone();
        let title = PageHeader::new(self.app.read(cx).t(nav::DOWNLOADS));
        let nothing = page.is_empty().then(|| parts::nothing(self, cx));
        let current = page.current.as_ref();
        let current = current.map(|card| parts::current(self, card, window, cx));
        let body = div()
            .child(div().mb(px(BELOW_THE_TITLE)).child(title))
            .children(nothing)
            .children(current)
            .children(parts::queue(self, cx))
            .children(parts::finished(self, cx));
        page_no_wider_than(WIDEST, SCREEN, &self.app, body, cx)
    }
}

#[cfg(test)]
mod tests;
