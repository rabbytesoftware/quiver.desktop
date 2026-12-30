use gpui::{App, Context, Window};
use quiver_state::remote::{HostCommand, HostRow};
use quiver_ui::{open_menu, MenuLine, MenuPlace};

use super::removing::ask_to_remove;
use super::renaming::open_renaming;
use super::RemoteView;

impl RemoteView {
    pub(super) fn open_host_menu(
        &self,
        host: &HostRow,
        place: MenuPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let commands = host.commands();
        let model = self.app.read(cx);
        let labels = commands.iter().map(|command| model.t(command.label()));
        let lines = labels.map(MenuLine::item).collect();
        let (view, host) = (cx.entity(), host.clone());
        let pick = move |line: usize, window: &mut Window, cx: &mut App| {
            let Some(command) = commands.get(line).copied() else {
                return;
            };
            view.update(cx, |view, cx| view.carry_out(&host, command, window, cx));
        };
        open_menu(place, lines, pick, window, cx);
    }

    pub(super) fn carry_out(
        &self,
        host: &HostRow,
        command: HostCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.clone();
        match command {
            HostCommand::SwitchTo => app.update(cx, |app, cx| app.go_to_host(&host.id, cx)),
            HostCommand::Rename => open_renaming(&app, host, window, cx),
            HostCommand::Remove => ask_to_remove(&app, host, window, cx),
        }
    }
}
