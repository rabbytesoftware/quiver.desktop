use std::collections::HashMap;

use super::commands::{render_help, ConsoleCommand};
use super::console_effect::ConsoleEffect;
use super::entries::{NewEntry, Note, Stream, StreamState, Support, Tone};
use super::exec::ExecOutput;
use super::frames::LogFrame;
use super::reading::Reading;
use super::ring::append_capped;
use super::state::{ConsoleState, BUFFER_CAP};
use super::stream::{LogStream, StreamAction};
use super::timer_kind::TimerKind;
use super::versions::CoreVersions;

pub const FLUSH_MS: u64 = 50;

#[derive(Debug, Default)]
pub struct ConsoleController {
    pub state: ConsoleState,
    ready: bool,
    epoch: u64,
    is_lost: bool,
    reading: Reading,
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
                    self.stream_is(state);
                }
            }
        }
    }

    fn stream_is(
        &mut self,
        state: StreamState,
    ) {
        match state {
            StreamState::Connecting => self.replay = Some(vec![]),
            StreamState::Reconnecting => {
                self.replay = Some(vec![]);
                self.is_lost = true;
            }
            StreamState::Live => self.is_lost = false,
            StreamState::Idle => self.replay = None,
        }
        self.state.set_stream(state);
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
        self.is_lost
    }

    pub fn set_open(
        &mut self,
        open: bool,
    ) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        let changed = self.state.open != open;
        self.state.set_open(open);
        if !changed {
            return fx;
        }
        self.stop_reading(&mut fx);
        if open && self.ready {
            fx.push(self.read_anew());
        }
        self.reconcile(&mut fx);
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
            self.stop_reading(&mut fx);
        }
        if changed {
            self.epoch += 1;
            self.flush(&mut fx);
            let actions = self.stream.stop();
            self.apply_stream(actions, &mut fx);
            self.end_runs(&mut fx);
            self.queue.clear();
            self.replay = None;
            self.state.adopt(connection_id);
            self.is_lost = false;
        }
        if !ready && self.state.versions.is_some() {
            self.is_lost = true;
        }
        if ready && self.state.support == Support::Unsupported {
            self.is_lost = false;
        }
        if ready && (changed || became_ready) {
            fx.push(self.read_anew());
        }
        self.reconcile(&mut fx);
        fx
    }

    fn read_anew(&mut self) -> ConsoleEffect {
        self.state.commands_loaded = false;
        let read = self.reading.begin();
        ConsoleEffect::FetchVersions { read }
    }

    fn not_read(
        &mut self,
        note: Note,
    ) -> Vec<ConsoleEffect> {
        if !self.state.open {
            return vec![];
        }
        if !self.reading.has_failed() {
            self.say_error(note);
        }
        vec![ConsoleEffect::StartTimer {
            kind: TimerKind::Reading,
            ms: self.reading.wait_longer(),
        }]
    }

    fn stop_reading(
        &mut self,
        fx: &mut Vec<ConsoleEffect>,
    ) {
        if self.reading.has_failed() {
            let kind = TimerKind::Reading;
            fx.push(ConsoleEffect::CancelTimer { kind });
        }
        self.reading.end();
    }

    pub fn on_versions(
        &mut self,
        read: u64,
        versions: Option<CoreVersions>,
    ) -> Vec<ConsoleEffect> {
        if !self.reading.is_newest(read) {
            return vec![];
        }
        let Some(versions) = versions else {
            return self.not_read(Note::VersionsUnavailable);
        };
        let mut fx = Vec::new();
        self.state.set_versions(Some(versions));
        if self.state.support == Support::Supported {
            fx.push(ConsoleEffect::FetchCommands { read });
        } else {
            self.is_lost = false;
            self.reading.succeed();
        }
        self.reconcile(&mut fx);
        fx
    }

    pub fn on_commands(
        &mut self,
        read: u64,
        commands: Option<Vec<ConsoleCommand>>,
    ) -> Vec<ConsoleEffect> {
        if !self.reading.is_newest(read) {
            return vec![];
        }
        let Some(commands) = commands else {
            return self.not_read(Note::HelpUnavailable);
        };
        self.reading.succeed();
        self.state.set_commands(commands);
        vec![]
    }

    pub fn on_help(
        &mut self,
        epoch: u64,
        read: u64,
        commands: Option<Vec<ConsoleCommand>>,
    ) {
        if epoch != self.epoch {
            return;
        }
        let Some(commands) = commands else {
            return self.say_error(Note::HelpUnavailable);
        };
        self.show_help(&commands);
        if self.reading.is_newest(read) {
            self.state.set_commands(commands);
        }
    }

    fn say_error(
        &mut self,
        note: Note,
    ) {
        let tone = Tone::Error;
        self.state.push(vec![NewEntry::Note { tone, note }]);
    }

    fn show_help(
        &mut self,
        commands: &[ConsoleCommand],
    ) {
        let lines = render_help(commands)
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
    ) -> Option<Vec<ConsoleEffect>> {
        if self.state.support == Support::Unsupported {
            return None;
        }
        let text = line.trim();
        if text.is_empty() {
            return Some(vec![]);
        }
        self.state.follow_tail();
        self.state.remember(text);
        if text == "clear" {
            self.state.clear();
            return Some(vec![]);
        }
        self.state.push(vec![NewEntry::Cmd {
            text: text.to_owned(),
            at: now_ms,
        }]);
        match text {
            "help" => Some(self.help()),
            _ => Some(vec![self.start_run(text)]),
        }
    }

    fn help(&mut self) -> Vec<ConsoleEffect> {
        if !self.state.commands_loaded {
            let (epoch, read) = (self.epoch, self.reading.newest());
            return vec![ConsoleEffect::FetchHelp { epoch, read }];
        }
        self.show_help(&self.state.commands.clone());
        vec![]
    }

    fn start_run(
        &mut self,
        line: &str,
    ) -> ConsoleEffect {
        let run = self.next_run;
        self.next_run += 1;
        self.runs.insert(run, ExecOutput::default());
        ConsoleEffect::StartExec {
            run,
            line: line.to_owned(),
        }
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

    pub fn running(&self) -> usize {
        self.runs.len()
    }

    fn end_runs(
        &mut self,
        fx: &mut Vec<ConsoleEffect>,
    ) -> Vec<NewEntry> {
        let mut runs: Vec<_> = self.runs.drain().collect();
        runs.sort_unstable_by_key(|(run, _)| *run);
        let mut unfinished = Vec::new();
        for (run, mut output) in runs {
            unfinished.extend(output.flush());
            fx.push(ConsoleEffect::CancelExec { run });
        }
        unfinished
    }

    pub fn cancel_running(&mut self) -> Vec<ConsoleEffect> {
        let mut fx = Vec::new();
        if self.runs.is_empty() {
            return fx;
        }
        let mut entries = self.end_runs(&mut fx);
        entries.push(NewEntry::Note {
            tone: Tone::Info,
            note: Note::Cancelled,
        });
        self.state.push(entries);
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
            self.stop_reading(&mut fx);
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
        self.stop_reading(&mut fx);
        let actions = self.stream.stop();
        self.apply_stream(actions, &mut fx);
        self.end_runs(&mut fx);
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
