mod lines;
mod reads;
mod running;
mod stream;
mod timers;

use gpui::Context;
use quiver_state::console::ConsoleEffect;

use super::ConsoleDock;

pub(super) use running::exec_id;

impl ConsoleDock {
    pub(super) fn run_effects(
        &mut self,
        effects: Vec<ConsoleEffect>,
        cx: &mut Context<Self>,
    ) {
        for effect in effects {
            self.run_effect(effect, cx);
        }
        cx.notify();
    }

    fn run_effect(
        &mut self,
        effect: ConsoleEffect,
        cx: &mut Context<Self>,
    ) {
        match effect {
            ConsoleEffect::FetchVersions { read } => self.fetch_versions(read, cx),
            ConsoleEffect::FetchCommands { read } => self.fetch_commands(read, cx),
            ConsoleEffect::FetchHelp { epoch, read } => self.fetch_help(epoch, read, cx),
            ConsoleEffect::OpenStream { path, attempt } => self.open_stream(path, attempt, cx),
            ConsoleEffect::CloseStream { attempt } => {
                self.streams.remove(&attempt);
            }
            ConsoleEffect::StartTimer { kind, ms } => self.start_timer(kind, ms, cx),
            ConsoleEffect::CancelTimer { kind } => {
                self.timers.remove(&kind);
            }
            ConsoleEffect::StartExec { run, line } => self.start_command(run, line, cx),
            ConsoleEffect::CancelExec { run } => {
                self.running.cancel(&exec_id(run));
                self.commands.remove(&run);
            }
        }
    }
}
