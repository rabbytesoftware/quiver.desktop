use std::rc::Rc;

use gpui::prelude::*;
use gpui::{Context, Entity};
use quiver_state::arrow_details::channel::ChannelSelection;
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::arrow_details::reading::{identity_of, ArrowReader, ReadArrow, ReadFailure};
use quiver_state::domain::{ArrowDetail, DownloadJob};
use quiver_state::observable::Store;
use quiver_state::queries::keys::{arrow_detail_key, QueryKey};
use tokio::task::AbortHandle;

use super::shown::Shown;
use crate::bridge::{follow_store, observe_store};
use crate::demo::Condition;
use crate::model::AppModel;
use crate::services::AppServices;
use crate::views::measured_banner::MeasuredBanner;

pub struct ShownArrow {
    app: Entity<AppModel>,
    asked: String,
    read: Store<ReadArrow>,
    reading: Option<AbortHandle>,
    shown: Shown,
    picked: ChannelSelection,
    banner: Entity<MeasuredBanner>,
}

fn demo_read(
    services: &AppServices,
    asked: &str,
) -> ReadArrow {
    let identity = identity_of(&services.arrows, asked);
    let entry = services.arrows.entry(&identity);
    let failure = match Condition::from_environment() {
        Some(Condition::Loading) => None,
        Some(Condition::Failed | Condition::Unreachable) => Some(ReadFailure::Refused),
        Some(Condition::Empty) | None => entry.is_none().then_some(ReadFailure::NotFound),
    };
    ReadArrow {
        host: services.host.id(),
        identity,
        failure,
        detail: entry.as_ref().map(crate::demo::arrow::detail),
    }
}

impl ShownArrow {
    pub fn new(
        app: Entity<AppModel>,
        asked: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        let is_demo = app.read(cx).demo;
        let read = Store::new(match is_demo {
            true => demo_read(&services, &asked),
            false => ReadArrow::default(),
        });
        let reader = ArrowReader {
            api: services.api.clone(),
            host: services.host.clone(),
            arrows: services.arrows.clone(),
            queries: services.queries.clone(),
            status: services.status.clone(),
        };
        follow_store(cx, &read, Self::look_again);
        observe_store(cx, &app.read(cx).core_versions.clone());
        follow_store(cx, services.arrows.store(), Self::look_again);
        follow_store(cx, services.downloads.store(), Self::look_again);
        follow_store(cx, services.host.store(), Self::look_again);
        follow_store(cx, services.status.store(), Self::look_again);
        follow_store(cx, services.starts.tries().store(), Self::look_again);
        follow_store(cx, services.starts.tries().closed_runs(), Self::look_again);
        let is_first_launch = !app.read(cx).first_launch.is_over();
        if is_first_launch {
            cx.observe(&app, |arrow, _, cx| arrow.look_again(cx))
                .detach();
        }
        let reading = (!is_demo && !is_first_launch).then(|| {
            let work = reader.follow(asked.clone(), read.clone());
            services.handle().spawn(work).abort_handle()
        });
        let mut arrow = Self {
            app,
            asked,
            read,
            reading,
            shown: Shown::nothing(),
            picked: ChannelSelection::default(),
            banner: cx.new(|_| MeasuredBanner::default()),
        };
        arrow.follow_the_banner(cx);
        arrow.look_again(cx);
        arrow
    }

    pub fn app(&self) -> &Entity<AppModel> {
        &self.app
    }

    pub fn key(
        &self,
        cx: &gpui::App,
    ) -> QueryKey {
        let services = &self.app.read(cx).services;
        arrow_detail_key(&identity_of(&services.arrows, &self.asked))
    }

    pub fn asked(&self) -> &str {
        &self.asked
    }

    pub fn detail(&self) -> Option<&ArrowDetail> {
        self.shown.detail.as_deref()
    }

    pub fn page(&self) -> Option<&ArrowPage> {
        self.shown.page.as_deref()
    }

    pub fn whole(&self) -> Option<(Rc<ArrowDetail>, Rc<ArrowPage>)> {
        self.shown.detail.clone().zip(self.shown.page.clone())
    }

    pub fn failure(&self) -> Option<ReadFailure> {
        self.shown.failure
    }

    pub fn banner(&self) -> &Entity<MeasuredBanner> {
        &self.banner
    }

    pub fn picked(&self) -> &ChannelSelection {
        &self.picked
    }

    pub fn pick(
        &mut self,
        change: impl FnOnce(&mut ChannelSelection),
        cx: &mut Context<Self>,
    ) {
        change(&mut self.picked);
        cx.notify();
    }

    pub fn job(
        &self,
        cx: &gpui::App,
    ) -> Option<DownloadJob> {
        let services = &self.app.read(cx).services;
        let downloads = services.downloads.of(&services.host.id());
        let namespace = &self.detail()?.namespace;
        downloads.active_job(namespace).cloned()
    }

    fn look_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let found = Shown::of(&self.read.snapshot(), self.app.read(cx));
        if found == self.shown {
            return;
        }
        self.keep_the_pick(found.detail.as_deref());
        self.shown = found;
        self.follow_the_banner(cx);
        cx.notify();
    }

    fn follow_the_banner(
        &self,
        cx: &mut Context<Self>,
    ) {
        let url = match self.shown.page.as_ref() {
            Some(page) => page.hero.banner.clone(),
            None => {
                let card = self.app.read(cx).opened_card();
                card.and_then(|card| card.banner.clone())
            }
        };
        self.banner
            .update(cx, |banner, cx| banner.follow(url.as_deref(), cx));
    }

    fn keep_the_pick(
        &mut self,
        found: Option<&ArrowDetail>,
    ) {
        let versions = |detail: &ArrowDetail| (detail.selector.clone(), detail.channels.clone());
        let before = self.shown.detail.as_deref().map(versions);
        if found.map(versions) == before {
            return;
        }
        self.picked = found.map(ChannelSelection::of).unwrap_or_default();
    }
}

impl Drop for ShownArrow {
    fn drop(&mut self) {
        if let Some(reading) = &self.reading {
            reading.abort();
        }
    }
}
