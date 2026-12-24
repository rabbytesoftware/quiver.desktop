mod asking;
mod carried_job;
mod dragging;
mod parts;
mod system_clock;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Subscription, Task, Window};
use quiver_core_client::NewRoute;
use quiver_state::downloads::{downloads_page, Clock, DownloadsPage, DropTarget};
use quiver_state::i18n::en::nav;
use quiver_ui::PageHeader;

pub use self::asking::{close_failed_job, press_job};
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
    read_clock: Rc<dyn Fn() -> Clock>,
    clock: Clock,
    _next_day: Task<()>,
    _activation: Subscription,
}

impl DownloadsView {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::by_the_clock(app, Rc::new(system_clock), window, cx)
    }

    fn by_the_clock(
        app: Entity<AppModel>,
        read_clock: Rc<dyn Fn() -> Clock>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        follow_store(cx, services.downloads.store(), Self::refresh);
        follow_store(cx, services.arrows.store(), Self::refresh);
        follow_store(cx, services.host.store(), Self::refresh);
        let banner = cx.new(|_| MeasuredBanner::default());
        cx.observe(&banner, |_, _, cx| cx.notify()).detach();
        let activation = cx.observe_window_activation(window, |view, window, cx| {
            if window.is_window_active() {
                view.ask_the_time(cx);
            }
        });
        let clock = read_clock();
        let mut view = Self {
            app,
            page: Rc::default(),
            over: None,
            banner,
            read_clock,
            clock,
            _next_day: Task::ready(()),
            _activation: activation,
        };
        view.ask_the_time(cx);
        view.refresh(cx);
        view
    }

    fn ask_the_time(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.clock = (self.read_clock)();
        let tomorrow = cx.background_executor().timer(self.clock.until_tomorrow());
        self._next_day = cx.spawn(async move |view, cx| {
            tomorrow.await;
            if view.update(cx, Self::ask_the_time).is_err() {
                log::debug!("the downloads page closed before the day changed");
            }
        });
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
        if self.page.finished != page.finished {
            self.ask_the_time(cx);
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
