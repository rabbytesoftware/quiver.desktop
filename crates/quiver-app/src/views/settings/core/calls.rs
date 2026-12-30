use gpui::{App, Context, Entity, WeakEntity};
use quiver_state::arrow_details::invoke::ActionFailure;
use quiver_state::domain::QUIVER_CORE_NAMESPACE;
use quiver_state::i18n::en::settings as keys;
use quiver_state::queries::arrow::fetch_channels;
use quiver_state::refused::RefusedPress;
use quiver_state::settings::engine_io::{load_path, setup_path};
use quiver_state::settings::{answer_of, refusal_in, Patched};
use quiver_state::Error;
use serde_json::Value;

use super::CoreSettings;
use crate::demo::settings as demo;
use crate::model::AppModel;

impl CoreSettings {
    pub(super) fn load(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).demo {
            return self.show_demo(cx);
        }
        self.load_config(cx);
        self.load_channels(cx);
        self.load_path(cx);
    }

    fn show_demo(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.engine = demo::CoreAnswer::from_environment().engine();
        self.path.loaded(Ok(demo::path()));
        self.channels = Some(Ok(demo::channels()));
        self.engine_changed(cx);
    }

    pub(super) fn read_the_config_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.is_config_wanted && !self.app.read(cx).demo {
            self.load_config(cx);
        }
    }

    pub(super) fn read_what_is_missing(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if !self.is_config_wanted {
            return;
        }
        if !self.engine.is_read() {
            self.load_config(cx);
        }
        if !matches!(self.channels, Some(Ok(_))) {
            self.load_channels(cx);
        }
        if !self.path.is_read() {
            self.load_path(cx);
        }
    }

    pub fn load_config(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.engine.begin_load();
        let asked = self.app.read(cx).services.core_config.read(&self.host);
        self.ask(
            answer_of(asked),
            |settings, config, cx| {
                settings
                    .engine
                    .loaded(config.map_err(|error| error.to_string()));
                settings.engine_changed(cx);
            },
            cx,
        );
        cx.notify();
    }

    pub fn patch(
        &mut self,
        patch: Value,
        cx: &mut Context<Self>,
    ) {
        self.engine.begin_patch();
        let (app, settings) = (self.app.clone(), cx.weak_entity());
        let (model, host) = (app.read(cx), self.host.clone());
        let asked = model.services.core_config.patch(&host, patch);
        let answer = model.handle().spawn(answer_of(asked));
        cx.spawn(async move |_, cx| {
            let answer = answer
                .await
                .unwrap_or_else(|error| Err(Error::Backend(error.to_string())));
            cx.update(|cx| tell(&app, &settings, &host, answer, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn patch_answered(
        &mut self,
        answer: Patched,
        cx: &mut Context<Self>,
    ) {
        self.engine.patched(answer);
        self.engine_changed(cx);
    }

    pub fn load_channels(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.channels = None;
        let api = self.app.read(cx).services.api.clone();
        self.ask(
            async move { fetch_channels(api.as_ref(), QUIVER_CORE_NAMESPACE).await },
            |settings, channels, _| {
                settings.channels = Some(channels.map_err(|error| ActionFailure::from(&error)));
            },
            cx,
        );
        cx.notify();
    }

    fn load_path(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.path.begin_load();
        let api = self.app.read(cx).services.api.clone();
        self.ask(
            async move { load_path(api.as_ref()).await },
            |settings, status, _| settings.path.loaded(status),
            cx,
        );
    }

    pub fn set_up_path(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.path.begin_setup();
        let api = self.app.read(cx).services.api.clone();
        self.press(
            keys::ENGINE_PATH_NOT_SET_UP,
            async move { setup_path(api.as_ref()).await },
            |settings, status, _| settings.path.setup_ended(status),
            cx,
        );
        cx.notify();
    }
}

fn tell(
    app: &Entity<AppModel>,
    settings: &WeakEntity<CoreSettings>,
    host: &str,
    answer: Patched,
    cx: &mut App,
) {
    let is_here = app.read(cx).services.host.id() == host;
    let settings = settings.upgrade().filter(|_| is_here);
    if settings.is_none() || answer.is_err() {
        app.update(cx, |app, cx| refuse_patch(app, &answer, cx));
    }
    if let Some(settings) = settings {
        settings.update(cx, |settings, cx| settings.patch_answered(answer, cx));
    }
}

fn refuse_patch(
    app: &mut AppModel,
    answer: &Patched,
    cx: &mut Context<AppModel>,
) {
    if let Some(reason) = refusal_in(answer, &app.translator) {
        let press = RefusedPress::saying(app.t(keys::NOT_CHANGED), reason);
        app.refuse(press, cx);
    }
}
