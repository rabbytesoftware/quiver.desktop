use gpui::Context;
use quiver_state::console::{parse_commands, parse_versions, CommandsFor};
use quiver_state::core_api::CoreApiExt;

use crate::bridge::spawn_action;
use crate::views::console::ConsoleDock;

const VERSIONS: &str = "/versions";
const COMMANDS: &str = "/v0/console/commands";

impl ConsoleDock {
    pub(super) fn fetch_versions(
        &mut self,
        epoch: u64,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        let read = async move { parse_versions(&api.get_json(VERSIONS).await.ok()?) };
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
        let read = async move { Some(parse_commands(&api.get_json(COMMANDS).await.ok()?)) };
        spawn_action(cx, &handle, read, move |dock: &mut Self, commands, cx| {
            dock.controller.on_commands(epoch, commands, wanted);
            cx.notify();
        });
    }
}
