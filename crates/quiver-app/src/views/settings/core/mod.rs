mod calls;
#[cfg(test)]
pub(in crate::views::settings) mod testing;
mod updates;

use std::future::Future;
use std::sync::Arc;

use gpui::{Context, Entity};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::domain::ArrowChannel;
use quiver_state::i18n::Key;
use quiver_state::settings::core_options::{core_option_rows, CoreOptionRow};
use quiver_state::settings::{
    build_engine_model, typed_settings, EngineModel, EngineState, PathStore, QuiverPart,
    TypedValue, UpdateCard,
};
use quiver_state::transport::api::RawFetch;
use quiver_state::Error;

use crate::bridge::{follow_store, spawn_action};
use crate::model::AppModel;
use crate::services::TransportCoreApi;

pub(super) struct CoreSettings {
    app: Entity<AppModel>,
    pub raw: Arc<dyn RawFetch>,
    host: String,
    is_config_wanted: bool,
    pub engine: EngineState,
    pub model: Option<EngineModel>,
    pub options: Vec<(Key, Vec<CoreOptionRow>)>,
    pub typed: Vec<TypedValue>,
    pub path: PathStore,
    pub channels: Option<Result<Vec<ArrowChannel>, ActionFailure>>,
    desktop: UpdateCard,
    core: UpdateCard,
}

impl CoreSettings {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::read_parts);
        follow_store(cx, services.host.store(), Self::follow_host);
        let raw = Arc::new(TransportCoreApi::new(services.manager.clone()));
        let mut settings = Self::of_host(app, raw, services.host.id());
        settings.read_parts(cx);
        settings
    }

    fn of_host(
        app: Entity<AppModel>,
        raw: Arc<dyn RawFetch>,
        host: String,
    ) -> Self {
        Self {
            app,
            raw,
            host,
            is_config_wanted: false,
            engine: EngineState::default(),
            model: None,
            options: Vec::new(),
            typed: Vec::new(),
            path: PathStore::default(),
            channels: None,
            desktop: UpdateCard::default(),
            core: UpdateCard::default(),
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

    pub fn card(
        &self,
        part: QuiverPart,
    ) -> &UpdateCard {
        match part {
            QuiverPart::Desktop => &self.desktop,
            QuiverPart::Core => &self.core,
        }
    }

    pub fn card_mut(
        &mut self,
        part: QuiverPart,
    ) -> &mut UpdateCard {
        match part {
            QuiverPart::Desktop => &mut self.desktop,
            QuiverPart::Core => &mut self.core,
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
        *self = Self::of_host(self.app.clone(), self.raw.clone(), host);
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

fn to_failure(error: Error) -> ActionFailure {
    match error {
        Error::Api(api) => ActionFailure {
            status: Some(api.status).filter(|status| *status != 0),
            message: api.message,
        },
        other => ActionFailure {
            status: None,
            message: other.to_string(),
        },
    }
}
