use std::collections::HashMap;

use super::commands::{render_help, ConsoleCommand};
use super::commands_for::CommandsFor;
use super::console_effect::ConsoleEffect;
use super::entries::{NewEntry, Note, Stream, StreamState, Support, Tone};
use super::exec::ExecOutput;
use super::frames::LogFrame;
use super::ring::append_capped;
use super::state::{ConsoleState, BUFFER_CAP};
use super::stream::{LogStream, StreamAction, RECONNECT_BASE_MS, RECONNECT_MAX_MS};
use super::timer_kind::TimerKind;
use super::versions::CoreVersions;

pub const FLUSH_MS: u64 = 50;

#[derive(Debug, Default)]
pub struct ConsoleController {
    pub state: ConsoleState,
    ready: bool,
    epoch: u64,
    reading_wait_ms: Option<u64>,
    stream: LogStream,
    queue: Vec<LogFrame>,
    replay: Option<Vec<LogFrame>>,
    flush_pending: bool,
    runs: HashMap<u64, ExecOutput>,
    next_run: u64,
}

impl ConsoleController {
    fn reconcile(
        &mut self,
        fx: &mut Vec<ConsoleEffect>,
    ) {
        let wanted = self.state.open && self.state.support == Support::Supported && self.ready;
        if wanted && !self.stream.running() {
            let actions = self.stream.start(self.state.cursor);
            self.apply_stream(actions, fx);
        }
        if !wanted && self.stream.running() {
            self.flush(fx);
            let actions = self.stream.stop();
            self.apply_stream(actions, fx);
        }
    }

    fn apply_stream(
        &mut self,
        actions: Vec<StreamAction>,
        fx: &mut Vec<ConsoleEffect>,
    ) {
        for action in actions {
            match action {
                StreamAction::Open { path, attempt } => {
                    self.state.replay_begins();
                    fx.push(ConsoleEffect::OpenStream { path, attempt });
                }
                StreamAction::Close { attempt } => fx.push(ConsoleEffect::CloseStream { attempt }),
                StreamAction::Wait { ms } => fx.push(ConsoleEffect::StartTimer {
                    kind: TimerKind::Backoff,
                    ms,
                }),
                StreamAction::CancelWait => fx.push(ConsoleEffect::CancelTimer {
                    kind: TimerKind::Backoff,
                }),
                StreamAction::State(state) => {
                    match state {
                        StreamState::Connecting | StreamState::Reconnecting => {
                            self.replay = Some(vec![])
                        }
                        StreamState::Idle => self.replay = None,
                        StreamState::Live => {}
                    }
                    self.state.set_stream(state);
                }
            }
        }
    }

    fn flush(
        &mut self,
        fx: &mut Vec<ConsoleEffect>,
    ) {
        if self.flush_pending {
            fx.push(ConsoleEffect::CancelTimer {
                kind: TimerKind::Flush,
            });
            self.flush_pending = false;
        }
        if !self.queue.is_empty() {
            let frames = std::mem::take(&mut self.queue);
            self.state.ingest(frames);
        }
    }

    pub fn is_reconnecting(&self) -> bool {
        let is_lost = !self.ready && self.state.versions.is_some();
        is_lost || self.state.stream == StreamState::Reconnecting
    }

    pub fn set_open(
        &mut self,
        open: bool,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        let changed = self.state.open != open;
        self.state.set_open(open);
        if changed && open && self.ready {
            fx.push(self.read_anew());
        }
        if changed {
            self.reconcile(&mut fx);
        }
        fx
    }

    pub fn sync(
        &mut self,
        connection_id: &str,
        ready: bool,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        let changed = self.state.connection_id.as_deref() != Some(connection_id);
        let became_ready = ready && !self.ready;
        self.ready = ready;
        if changed || became_ready || !ready {
            self.stop_asking_again(&mut fx);
        }
        if changed {
            self.epoch += 1;
            self.flush(&mut fx);
            let actions = self.stream.stop();
            self.apply_stream(actions, &mut fx);
            self.cancel_runs(&mut fx);
            self.queue.clear();
            self.replay = None;
            self.state.adopt(connection_id);
        }
        if ready && (changed || became_ready) {
            fx.push(self.read_anew());
        }
        self.reconcile(&mut fx);
        fx
    }

    fn read_anew(&mut self) -> ConsoleEffect {
        self.state.commands_loaded = false;
        ConsoleEffect::FetchVersions { epoch: self.epoch }
    }

    fn not_read(
        &mut self,
        note: Note,
    ) -> Vec<ConsoleEffect> {
        if self.reading_wait_ms.is_none() {
            self.say_error(note);
        }
        let doubled = |waited: u64| (waited * 2).min(RECONNECT_MAX_MS);
        let ms = self.reading_wait_ms.map_or(RECONNECT_BASE_MS, doubled);
        self.reading_wait_ms = Some(ms);
        let kind = TimerKind::Reading;
        vec![ConsoleEffect::StartTimer { kind, ms }]
    }

    fn stop_asking_again(
        &mut self,
        fx: &mut Vec<ConsoleEffect>,
    ) {
        if self.reading_wait_ms.take().is_some() {
            let kind = TimerKind::Reading;
            fx.push(ConsoleEffect::CancelTimer { kind });
        }
    }

    pub fn on_versions(
        &mut self,
        epoch: u64,
        versions: Option<CoreVersions>,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        if epoch != self.epoch {
            return fx;
        }
        let Some(versions) = versions else {
            return self.not_read(Note::VersionsUnavailable);
        };
        self.state.set_versions(Some(versions));
        let has_commands = self.state.support == Support::Supported;
        if !has_commands || self.state.commands_loaded {
            self.stop_asking_again(&mut fx);
        } else {
            fx.push(ConsoleEffect::FetchCommands {
                epoch,
                wanted: CommandsFor::Completion,
            });
        }
        self.reconcile(&mut fx);
        fx
    }

    pub fn on_commands(
        &mut self,
        epoch: u64,
        commands: Option<Vec<ConsoleCommand>>,
        wanted: CommandsFor,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        if epoch != self.epoch {
            return fx;
        }
        match (commands, wanted) {
            (Some(commands), wanted) => {
                self.state.set_commands(commands);
                self.stop_asking_again(&mut fx);
                if wanted == CommandsFor::Help {
                    self.show_help();
                }
            }
            (None, CommandsFor::Completion) => return self.not_read(Note::HelpUnavailable),
            (None, CommandsFor::Help) => self.say_error(Note::HelpUnavailable),
        }
        fx
    }

    fn say_error(
        &mut self,
        note: Note,
    ) {
        let tone = Tone::Error;
        self.state.push(vec![NewEntry::Note { tone, note }]);
    }

    fn show_help(&mut self) {
        let lines = render_help(&self.state.commands)
            .into_iter()
            .map(|text| NewEntry::Out {
                stream: Stream::Stdout,
                text,
            })
            .collect();
        self.state.push(lines);
    }

    pub fn submit(
        &mut self,
        line: &str,
        now_ms: i64,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        let text = line.trim();
        if text.is_empty() {
            return fx;
        }
        self.state.follow_tail();
        self.state.remember(text);
        if text == "clear" {
            self.state.clear();
            return fx;
        }
        self.state.push(vec![NewEntry::Cmd {
            text: text.to_owned(),
            at: now_ms,
        }]);
        if text == "help" {
            if self.state.commands_loaded {
                self.show_help();
            } else {
                fx.push(ConsoleEffect::FetchCommands {
                    epoch: self.epoch,
                    wanted: CommandsFor::Help,
                });
            }
            return fx;
        }
        if self.state.support == Support::Unsupported {
            self.state.push(vec![NewEntry::Note {
                tone: Tone::Error,
                note: Note::Unsupported,
            }]);
            return fx;
        }
        let run = self.next_run;
        self.next_run += 1;
        self.runs.insert(run, ExecOutput::default());
        fx.push(ConsoleEffect::StartExec {
            run,
            line: text.to_owned(),
        });
        fx
    }

    pub fn exec_frame(
        &mut self,
        run: u64,
        text: &str,
    ) {
        let Some(output) = self.runs.get_mut(&run) else {
            return;
        };
        let step = output.on_frame(text);
        self.state.push(step.entries);
        if step.ended {
            self.runs.remove(&run);
        }
    }

    pub fn exec_closed(
        &mut self,
        run: u64,
    ) {
        let Some(mut output) = self.runs.remove(&run) else {
            return;
        };
        self.state.push(output.flush());
    }

    fn cancel_runs(
        &mut self,
        fx: &mut Vec<ConsoleEffect>,
    ) {
        let mut ids: Vec<u64> = self.runs.keys().copied().collect();
        ids.sort_unstable();
        for run in ids {
            if let Some(mut output) = self.runs.remove(&run) {
                output.abandon();
            }
            fx.push(ConsoleEffect::CancelExec { run });
        }
    }

    pub fn cancel_running(&mut self) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        if self.runs.is_empty() {
            return fx;
        }
        self.cancel_runs(&mut fx);
        self.state.push(vec![NewEntry::Note {
            tone: Tone::Info,
            note: Note::Cancelled,
        }]);
        fx
    }

    pub fn stream_opened(
        &mut self,
        attempt: u64,
    ) {
        let mut fx = Vec::new();
        let actions = self.stream.on_open(attempt);
        self.apply_stream(actions, &mut fx);
    }

    pub fn stream_frame(
        &mut self,
        attempt: u64,
        frame: LogFrame,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        if !self.stream.accepts(attempt) {
            return fx;
        }
        if matches!(frame, LogFrame::Ready { reset: true, .. }) {
            fx.push(self.read_anew());
        }
        match self.replay.as_mut() {
            None => self.queue.push(frame),
            Some(held) => {
                let is_ready = matches!(frame, LogFrame::Ready { .. });
                append_capped(held, vec![frame], BUFFER_CAP);
                if is_ready {
                    let replay = self.replay.take().unwrap_or_default();
                    self.queue.extend(replay);
                }
            }
        }
        if !self.queue.is_empty() && !self.flush_pending {
            self.flush_pending = true;
            fx.push(ConsoleEffect::StartTimer {
                kind: TimerKind::Flush,
                ms: FLUSH_MS,
            });
        }
        fx
    }

    pub fn stream_closed(
        &mut self,
        attempt: u64,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        let actions = self.stream.on_close(attempt);
        self.apply_stream(actions, &mut fx);
        fx
    }

    pub fn timer_elapsed(
        &mut self,
        kind: TimerKind,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        match kind {
            TimerKind::Flush => {
                self.flush_pending = false;
                self.flush(&mut fx);
            }
            TimerKind::Reading => fx.push(self.read_anew()),
            TimerKind::Backoff => {
                let actions = self.stream.on_timer(self.state.cursor);
                self.apply_stream(actions, &mut fx);
            }
        }
        fx
    }

    pub fn dispose(&mut self) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        let actions = self.stream.stop();
        self.apply_stream(actions, &mut fx);
        self.cancel_runs(&mut fx);
        if self.flush_pending {
            fx.push(ConsoleEffect::CancelTimer {
                kind: TimerKind::Flush,
            });
            self.flush_pending = false;
        }
        self.queue.clear();
        self.replay = None;
        fx
    }
}

#[cfg(test)]
#[path = "controller_tests/mod.rs"]
mod tests;
