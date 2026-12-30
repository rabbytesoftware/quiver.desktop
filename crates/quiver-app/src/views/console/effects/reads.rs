use std::sync::Arc;

use gpui::Context;
use quiver_state::console::{parse_commands, versions_answered, ConsoleCommand, CoreVersions};
use quiver_state::core_api::{CoreApi, CoreApiExt};

use crate::bridge::spawn_action;
use crate::views::console::ConsoleDock;

const VERSIONS: &str = "/versions";
const COMMANDS: &str = "/v0/console/commands";

async fn versions(api: Arc<dyn CoreApi>) -> Option<CoreVersions> {
    let answer = api.get_json(VERSIONS).await;
    let versions = versions_answered(&answer);
    if versions.is_none() {
        log::warn!("the console could not read {VERSIONS}: {answer:?}");
    }
    versions
}

async fn commands(api: Arc<dyn CoreApi>) -> Option<Vec<ConsoleCommand>> {
    let answer = api.get_json(COMMANDS).await;
    let commands = answer.as_ref().ok().and_then(parse_commands);
    if commands.is_none() {
        log::warn!("the console could not read {COMMANDS}: {answer:?}");
    }
    commands
}

impl ConsoleDock {
    pub(super) fn fetch_versions(
        &mut self,
        read: u64,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        spawn_action(
            cx,
            &handle,
            versions(api),
            move |dock: &mut Self, versions, cx| {
                let effects = dock.controller.on_versions(read, versions);
                dock.run_effects(effects, cx);
            },
        );
    }

    pub(super) fn fetch_commands(
        &mut self,
        read: u64,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        spawn_action(
            cx,
            &handle,
            commands(api),
            move |dock: &mut Self, commands, cx| {
                let effects = dock.controller.on_commands(read, commands);
                dock.run_effects(effects, cx);
            },
        );
    }

    pub(super) fn fetch_help(
        &mut self,
        epoch: u64,
        read: u64,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        spawn_action(
            cx,
            &handle,
            commands(api),
            move |dock: &mut Self, commands, cx| {
                dock.controller.on_help(epoch, read, commands);
                cx.notify();
            },
        );
    }
}
