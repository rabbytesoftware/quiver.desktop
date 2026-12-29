mod calls;
mod failed_runs;
mod pressing;
mod sending;
#[cfg(test)]
pub(in crate::views::settings) mod testing;
mod updates;

use std::future::Future;

use gpui::{App, Context, Entity};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::domain::ArrowChannel;
use quiver_state::i18n::Key;
use quiver_state::settings::core_options::{core_option_rows, CoreOptionRow};
use quiver_state::settings::{
    build_engine_model, typed_settings, EngineModel, EngineState, PathStore, QuiverUpdates,
    TypedValue,
};

use crate::bridge::{follow_store, spawn_action};
use crate::model::AppModel;

pub(super) struct CoreSettings {
    app: Entity<AppModel>,
    host: String,
    is_config_wanted: bool,
    pub engine: EngineState,
    pub model: Option<EngineModel>,
    pub options: Vec<(Key, Vec<CoreOptionRow>)>,
    pub typed: Vec<TypedValue>,
    pub path: PathStore,
    pub channels: Option<Result<Vec<ArrowChannel>, ActionFailure>>,
    pub updates: QuiverUpdates,
}

impl CoreSettings {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::read_parts);
        follow_store(cx, services.downloads.store(), Self::read_runs);
        let closed_runs = services.starts.tries().closed_runs();
        follow_store(cx, closed_runs, Self::read_runs);
        let status = services.status.store();
        follow_store(cx, status, Self::read_again_once_core_is_back);
        follow_store(cx, services.host.store(), Self::follow_host);
        let mut settings = Self::of_host(app, cx);
        settings.read_parts(cx);
        settings
    }

    fn of_host(
        app: Entity<AppModel>,
        cx: &App,
    ) -> Self {
        let host = app.read(cx).services.host.id();
        let mut updates = QuiverUpdates::default();
        updates.visit(&host);
        Self {
            host,
            app,
            is_config_wanted: false,
            engine: EngineState::default(),
            model: None,
            options: Vec::new(),
            typed: Vec::new(),
            path: PathStore::default(),
            channels: None,
            updates,
        }
    }

    pub fn want_config(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if !self.is_config_wanted {
            self.is_config_wanted = true;
            self.load(cx);
        }
    }

    fn follow_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let host = self.app.read(cx).services.host.id();
        if host == self.host {
            return;
        }
        let was_wanted = self.is_config_wanted;
        let mut updates = std::mem::take(&mut self.updates);
        updates.visit(&host);
        *self = Self {
            updates,
            ..Self::of_host(self.app.clone(), cx)
        };
        self.read_parts(cx);
        if was_wanted {
            self.want_config(cx);
        }
        cx.notify();
    }

    pub fn engine_changed(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.model = build_engine_model(&self.engine);
        self.options = core_option_rows(&self.engine).unwrap_or_default();
        self.typed = match &self.model {
            Some(model) => typed_settings(model, &self.options),
            None => Vec::new(),
        };
        cx.notify();
    }

    fn ask<R: Send + 'static>(
        &self,
        work: impl Future<Output = R> + Send + 'static,
        show: impl FnOnce(&mut Self, R, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let host = self.app.read(cx).services.host.id();
        let handle = self.app.read(cx).handle().clone();
        spawn_action(cx, &handle, work, move |settings: &mut Self, result, cx| {
            if settings.app.read(cx).services.host.id() == host {
                show(settings, result, cx);
                cx.notify();
            }
        });
    }
}
