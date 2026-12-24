use gpui::Context;
use quiver_state::domain::QUIVER_CORE_NAMESPACE;
use quiver_state::queries::arrow::fetch_channels;
use quiver_state::settings::engine_io::{load_config, load_path, patch_and_reload, setup_path};
use serde_json::Value;

use super::{to_failure, CoreSettings};
use crate::demo::settings as demo;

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
        self.engine.loaded(Ok(demo::config()));
        self.path.loaded(Ok(demo::path()));
        self.channels = Some(Ok(demo::channels()));
        self.engine_changed(cx);
    }

    pub fn load_config(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.engine.begin_load();
        let api = self.app.read(cx).services.api.clone();
        self.ask(
            async move { load_config(api.as_ref()).await },
            |settings, config, cx| {
                settings.engine.loaded(config);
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
        let api = self.app.read(cx).services.api.clone();
        let raw = self.raw.clone();
        self.ask(
            async move { patch_and_reload(raw.as_ref(), api.as_ref(), &patch).await },
            |settings, answer, cx| {
                settings.engine.patched(answer);
                settings.engine_changed(cx);
            },
            cx,
        );
        cx.notify();
    }

    pub fn load_channels(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.channels = None;
        let api = self.app.read(cx).services.api.clone();
        self.ask(
            async move { fetch_channels(api.as_ref(), QUIVER_CORE_NAMESPACE).await },
            |settings, channels, _| settings.channels = Some(channels.map_err(to_failure)),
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
        self.ask(
            async move { setup_path(api.as_ref()).await },
            |settings, status, _| settings.path.setup_done(status),
            cx,
        );
        cx.notify();
    }
}
