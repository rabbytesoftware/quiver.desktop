mod asking;
mod carried_job;
mod dragging;
mod parts;
mod system_clock;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, Subscription, Task, Window};
use quiver_core_client::NewRoute;
use quiver_state::downloads::{
    downloads_page, outside_to_read, Clock, DownloadsPage, DropTarget, ReadingOutside,
};
use quiver_state::i18n::en::nav;
use quiver_state::page_state::PageState;
use quiver_state::store::CatalogStatus;
use quiver_ui::PageHeader;

pub use self::asking::{close_failed_job, press_job};
use self::system_clock::system_clock;
use crate::bridge::follow_store;
use crate::model::{AppModel, Route};
use crate::views::grid_page::{content_width, failed, page};
use crate::views::measured_banner::MeasuredBanner;

const SCREEN: &str = "downloads";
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
        let arrows = &services.arrows;
        let row = |namespace: &str| {
            let row = arrows.entry(namespace);
            row.or_else(|| arrows.row_named(namespace))
        };
        let page = downloads_page(&downloads, row);
        if arrows.with_status().0 == CatalogStatus::Ready {
            self.read_outside(outside_to_read(&downloads, row), cx);
        }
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

    fn read_outside(
        &self,
        arrows: Vec<String>,
        cx: &App,
    ) {
        let model = self.app.read(cx);
        if arrows.is_empty() || model.demo {
            return;
        }
        let services = &model.services;
        let reading = ReadingOutside {
            api: services.api.clone(),
            downloads: services.downloads.clone(),
            host: services.host.id(),
            platform: services.host.platform(),
        };
        services.downloads.begin_outside(&reading.host, &arrows);
        services.handle().spawn(reading.read(arrows));
    }

    fn width(
        &self,
        window: &Window,
        cx: &App,
    ) -> f32 {
        content_width(self.app.read(cx), window)
    }

    fn failed(
        &self,
        cx: &App,
    ) -> Div {
        let services = self.app.read(cx).services.clone();
        failed(SCREEN, &self.app, cx, move || {
            services.downloads.try_again(&services.host.id());
        })
    }

    fn shown(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let current = self.page.current.as_ref();
        let current = current.map(|card| parts::current(self, card, window, cx));
        div()
            .children(current)
            .children(parts::queue(self, cx))
            .children(parts::finished(self, cx))
    }

    fn leave(
        &self,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.clone();
        cx.defer(move |cx| app.update(cx, show_discover_instead));
    }
}

fn show_discover_instead(
    app: &mut AppModel,
    cx: &mut Context<AppModel>,
) {
    if *app.route() == Route::Downloads {
        app.replace(Route::Home, cx);
    }
}

impl Render for DownloadsView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let title = PageHeader::new(self.app.read(cx).t(nav::DOWNLOADS));
        let title = div().mb(px(BELOW_THE_TITLE)).child(title);
        let body = match self.page.state {
            PageState::Failed => self.failed(cx),
            PageState::Loading => {
                let width = self.width(window, cx);
                div().child(title).child(parts::loading(self, width, cx))
            }
            PageState::Empty => div().child(title).child(parts::nothing(self, cx)),
            PageState::Shown => div().child(title).child(self.shown(window, cx)),
        };
        page(SCREEN, &self.app, body, cx)
    }
}

#[cfg(test)]
mod tests;
