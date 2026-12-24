use gpui::Context;
use quiver_state::console::{parse_commands, versions_answered, CommandsFor};
use quiver_state::core_api::{ApiError, CoreApiExt};

use crate::bridge::spawn_action;
use crate::views::console::ConsoleDock;

const VERSIONS: &str = "/versions";
const COMMANDS: &str = "/v0/console/commands";

fn not_read(
    path: &str,
    err: &ApiError,
) {
    log::warn!("the console could not read {path}: {err}");
}

impl ConsoleDock {
    pub(super) fn fetch_versions(
        &mut self,
        epoch: u64,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        let read = async move {
            let answer = api.get_json(VERSIONS).await;
            let answer = answer.inspect_err(|err| not_read(VERSIONS, err));
            let versions = versions_answered(&answer);
            if answer.is_ok() && versions.is_none() {
                log::warn!("the console could not make sense of what {VERSIONS} answered");
            }
            versions
        };
        spawn_action(cx, &handle, read, move |dock: &mut Self, versions, cx| {
            let effects = dock.controller.on_versions(epoch, versions);
            dock.run_effects(effects, cx);
        });
    }

    pub(super) fn fetch_commands(
        &mut self,
        epoch: u64,
        wanted: CommandsFor,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        let read = async move {
            let answer = api.get_json(COMMANDS).await;
            let answer = answer.inspect_err(|err| not_read(COMMANDS, err));
            answer.ok().map(|data| parse_commands(&data))
        };
        spawn_action(cx, &handle, read, move |dock: &mut Self, commands, cx| {
            let effects = dock.controller.on_commands(epoch, commands, wanted);
            dock.run_effects(effects, cx);
        });
    }
}
