use super::commands::ConsoleCommand;
use super::entries::{ConsoleEntry, NewEntry, Note, StreamState, Support, Tone};
use super::frames::{LogFrame, LogRecord};
use super::history::{push_history, step_history, Direction, HistoryCursor};
use super::raw_lines::RawLines;
use super::ring::append_capped;
use super::selection::Selected;
use super::versions::{supports_console, CoreVersions};

pub const BUFFER_CAP: usize = 5000;
pub const HISTORY_CAP: usize = 200;

#[derive(Clone, PartialEq, Debug)]
pub struct ConsoleState {
    pub open: bool,
    pub connection_id: Option<String>,
    pub support: Support,
    pub versions: Option<CoreVersions>,
    pub commands: Vec<ConsoleCommand>,
    pub commands_loaded: bool,
    pub stream: StreamState,
    pub entries: Vec<ConsoleEntry>,
    next_id: u64,
    pub cursor: Option<u64>,
    raw_lines: RawLines,
    pub expanded_id: Option<u64>,
    selected: Option<Selected>,
    pub tail: u64,
    pub revision: u64,
    pub draft: String,
    pub history: Vec<String>,
    pub history_cursor: HistoryCursor,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            open: false,
            connection_id: None,
            support: Support::Unknown,
            versions: None,
            commands: vec![],
            commands_loaded: false,
            stream: StreamState::Idle,
            entries: vec![],
            next_id: 1,
            cursor: None,
            raw_lines: RawLines::default(),
            expanded_id: None,
            selected: None,
            tail: 0,
            revision: 0,
            draft: String::new(),
            history: vec![],
            history_cursor: HistoryCursor::default(),
        }
    }
}

fn numbered(
    entries: Vec<NewEntry>,
    from: u64,
) -> Vec<ConsoleEntry> {
    entries
        .into_iter()
        .zip(from..)
        .map(|(body, id)| ConsoleEntry { id, body })
        .collect()
}

fn starts_again(frame: &LogFrame) -> bool {
    matches!(frame, LogFrame::Ready { reset: true, .. })
}

impl ConsoleState {
    pub fn set_open(
        &mut self,
        open: bool,
    ) {
        self.open = open;
    }

    pub fn adopt(
        &mut self,
        connection_id: &str,
    ) {
        if self.connection_id.as_deref() == Some(connection_id) {
            return;
        }
        *self = Self {
            open: self.open,
            connection_id: Some(connection_id.to_owned()),
            next_id: self.next_id,
            revision: self.revision + 1,
            history: std::mem::take(&mut self.history),
            ..Self::default()
        };
    }

    pub fn set_versions(
        &mut self,
        versions: Option<CoreVersions>,
    ) {
        self.support = match &versions {
            None => Support::Unknown,
            Some(v) if supports_console(Some(v)) => Support::Supported,
            Some(_) => Support::Unsupported,
        };
        self.versions = versions;
    }

    pub fn set_commands(
        &mut self,
        commands: Vec<ConsoleCommand>,
    ) {
        self.commands = commands;
        self.commands_loaded = true;
    }

    pub fn set_stream(
        &mut self,
        stream: StreamState,
    ) {
        self.stream = stream;
    }

    pub(super) fn replay_begins(&mut self) {
        self.raw_lines.replay_begins();
    }

    pub fn ingest(
        &mut self,
        frames: Vec<LogFrame>,
    ) {
        if frames.iter().any(starts_again) {
            self.forget_the_log();
        }
        let entries = frames
            .into_iter()
            .filter_map(|frame| self.entry_of(frame))
            .collect();
        self.push(entries);
    }

    fn forget_the_log(&mut self) {
        self.entries
            .retain(|entry| !matches!(entry.body, NewEntry::Log(_) | NewEntry::Raw(_)));
        self.cursor = None;
        self.raw_lines.cursor_moved();
        self.expanded_id = None;
        self.revision += 1;
        self.push(vec![NewEntry::Note {
            tone: Tone::Info,
            note: Note::Restarted,
        }]);
    }

    fn entry_of(
        &mut self,
        frame: LogFrame,
    ) -> Option<NewEntry> {
        match frame {
            LogFrame::Log(record) => self.unseen(record).map(NewEntry::Log),
            LogFrame::Ready { .. } => {
                self.raw_lines.replay_ended();
                None
            }
            LogFrame::Raw(text) => self.raw_lines.unseen(text).map(NewEntry::Raw),
        }
    }

    fn unseen(
        &mut self,
        record: LogRecord,
    ) -> Option<LogRecord> {
        if self.cursor.is_some_and(|cursor| record.seq <= cursor) {
            return None;
        }
        self.cursor = Some(record.seq);
        self.raw_lines.cursor_moved();
        Some(record)
    }

    pub fn push(
        &mut self,
        entries: Vec<NewEntry>,
    ) {
        let numbered = numbered(entries, self.next_id);
        self.next_id += numbered.len() as u64;
        append_capped(&mut self.entries, numbered, BUFFER_CAP);
        self.forget_a_selection_that_left();
    }

    pub fn select(
        &mut self,
        selected: Selected,
    ) {
        self.selected = Some(selected);
    }

    pub fn select_nothing(&mut self) {
        self.selected = None;
    }

    pub fn pressed_at(&self) -> Option<Selected> {
        self.selected
    }

    pub fn selected(&self) -> Option<Selected> {
        self.selected.filter(|selected| !selected.is_empty())
    }

    pub fn selected_entries(&self) -> &[ConsoleEntry] {
        self.selected.map_or(&[], |selected| {
            let (first, last) = (selected.first().entry, selected.last().entry);
            let starts = self.entries.partition_point(|entry| entry.id < first);
            let ends = self.entries.partition_point(|entry| entry.id <= last);
            &self.entries[starts..ends]
        })
    }

    fn forget_a_selection_that_left(&mut self) {
        if self.selected_entries().is_empty() {
            self.selected = None;
        }
    }

    pub fn index_of(
        &self,
        id: u64,
    ) -> Option<usize> {
        self.entries
            .binary_search_by_key(&id, |entry| entry.id)
            .ok()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.expanded_id = None;
        self.selected = None;
        self.revision += 1;
    }

    pub fn follow_tail(&mut self) {
        self.tail += 1;
    }

    pub fn toggle_expanded(
        &mut self,
        id: u64,
    ) {
        self.expanded_id = match self.expanded_id == Some(id) {
            true => None,
            false => Some(id),
        };
    }

    pub fn set_draft(
        &mut self,
        draft: &str,
    ) {
        self.draft = draft.to_owned();
        self.history_cursor = HistoryCursor::default();
    }

    pub fn remember(
        &mut self,
        line: &str,
    ) {
        self.history = push_history(&self.history, line, HISTORY_CAP);
        self.history_cursor = HistoryCursor::default();
        self.draft.clear();
    }

    pub fn step_history(
        &mut self,
        direction: Direction,
    ) {
        let step = step_history(&self.history, &self.history_cursor, &self.draft, direction);
        self.history_cursor = step.cursor;
        self.draft = step.text;
    }
}

#[cfg(test)]
mod tests {
    use super::super::frames::{LogLevel, LogRecord};
    use super::*;
    use crate::console::selection::TextPlace;
    use crate::console::versions::CONSOLE_FEATURE;

    fn record(seq: u64) -> LogFrame {
        LogFrame::Log(LogRecord {
            seq,
            iso: String::new(),
            level: LogLevel::Info,
            component: String::new(),
            msg: format!("m{seq}"),
            fields: vec![],
        })
    }

    fn seqs(state: &ConsoleState) -> Vec<u64> {
        state
            .entries
            .iter()
            .filter_map(|e| match &e.body {
                NewEntry::Log(r) => Some(r.seq),
                _ => None,
            })
            .collect()
    }

    fn cmd(text: &str) -> NewEntry {
        NewEntry::Cmd {
            text: text.into(),
            at: 0,
        }
    }

    #[test]
    fn ingest_advances_the_cursor_and_drops_records_at_or_below_it() {
        let mut s = ConsoleState::default();
        s.ingest(vec![
            record(1),
            record(2),
            LogFrame::Ready {
                seq: 2,
                reset: false,
            },
        ]);
        assert_eq!((seqs(&s), s.cursor), (vec![1, 2], Some(2)));
        s.ingest(vec![record(2), record(3)]);
        assert_eq!((seqs(&s), s.cursor), (vec![1, 2, 3], Some(3)));
    }

    #[test]
    fn a_reset_discards_the_old_daemons_lines_but_keeps_the_users_own() {
        let mut s = ConsoleState::default();
        s.ingest(vec![record(1), record(2)]);
        s.push(vec![cmd("arrow list")]);
        s.toggle_expanded(1);
        s.ingest(vec![
            record(1),
            LogFrame::Ready {
                seq: 1,
                reset: true,
            },
        ]);
        assert_eq!(
            seqs(&s),
            [1],
            "the replay of the new process, from its own seq 1"
        );
        assert_eq!(s.cursor, Some(1));
        assert_eq!(s.expanded_id, None);
        assert!(s
            .entries
            .iter()
            .any(|e| matches!(e.body, NewEntry::Cmd { .. })));
        assert!(s.entries.iter().any(|e| matches!(
            e.body,
            NewEntry::Note {
                note: Note::Restarted,
                ..
            }
        )));
    }

    #[test]
    fn raw_frames_are_shown_as_text() {
        let mut s = ConsoleState::default();
        s.ingest(vec![LogFrame::Raw("odd".into())]);
        assert_eq!(s.entries[0].body, NewEntry::Raw("odd".into()));
    }

    #[test]
    fn ids_never_repeat_and_the_buffer_keeps_the_newest_cap() {
        let mut s = ConsoleState::default();
        let many: Vec<NewEntry> = (0..BUFFER_CAP + 10).map(|i| cmd(&i.to_string())).collect();
        s.push(many);
        s.push(vec![cmd("last")]);
        assert_eq!(s.entries.len(), BUFFER_CAP);
        assert_eq!(
            s.entries.last().map(|e| e.id),
            Some((BUFFER_CAP + 11) as u64)
        );
        s.push(vec![]);
        assert_eq!(s.entries.len(), BUFFER_CAP);
        assert_eq!(s.index_of((BUFFER_CAP + 11) as u64), Some(BUFFER_CAP - 1));
        assert_eq!(s.index_of(1), None);
    }

    #[test]
    fn adopting_a_new_connection_resets_everything_but_history_and_openness() {
        let mut s = ConsoleState::default();
        s.adopt("local");
        s.set_open(true);
        s.ingest(vec![record(5)]);
        s.remember("arrow list");
        s.set_draft("half typed");
        s.adopt("local");
        assert_eq!(s.cursor, Some(5), "adopting the same connection is a no-op");
        s.adopt("remote-1");
        assert!(s.open);
        assert_eq!((s.entries.len(), s.cursor, s.draft.as_str()), (0, None, ""));
        assert_eq!(s.history, ["arrow list"]);
        assert_eq!(s.connection_id.as_deref(), Some("remote-1"));
    }

    #[test]
    fn a_selection_stays_with_its_lines_and_shrinks_when_they_leave() {
        let place = |entry, at| TextPlace { entry, at };
        let mut s = ConsoleState::default();
        s.push(vec![cmd("a"), cmd("b"), cmd("c")]);
        let selected = Selected::nothing_at(place(1, 0)).up_to(place(2, 1));
        s.select(selected);
        let ids = |s: &ConsoleState| -> Vec<u64> {
            s.selected_entries().iter().map(|entry| entry.id).collect()
        };
        for (more, wanted) in [(BUFFER_CAP - 3, vec![1, 2]), (1, vec![2]), (0, vec![2])] {
            s.push(vec![cmd("more"); more]);
            assert_eq!((s.selected(), ids(&s)), (Some(selected), wanted));
        }
        s.push(vec![cmd("last")]);
        assert_eq!((s.selected(), ids(&s)), (None, vec![]));
    }

    #[test]
    fn support_follows_what_versions_said() {
        let mut s = ConsoleState::default();
        s.set_versions(Some(CoreVersions {
            features: vec![CONSOLE_FEATURE.into()],
            ..CoreVersions::default()
        }));
        assert_eq!(s.support, Support::Supported);
        s.set_versions(Some(CoreVersions::default()));
        assert_eq!(s.support, Support::Unsupported);
        s.set_versions(None);
        assert_eq!(s.support, Support::Unknown);
    }

    #[test]
    fn history_walks_through_the_draft() {
        let mut s = ConsoleState::default();
        s.remember("one");
        s.remember("two");
        s.set_draft("typing");
        s.step_history(Direction::Up);
        assert_eq!(s.draft, "two");
        s.step_history(Direction::Up);
        assert_eq!(s.draft, "one");
        s.step_history(Direction::Down);
        s.step_history(Direction::Down);
        assert_eq!(s.draft, "typing");
    }

    #[test]
    fn clear_toggle_and_tail() {
        let mut s = ConsoleState::default();
        s.push(vec![cmd("a")]);
        s.toggle_expanded(1);
        assert_eq!(s.expanded_id, Some(1));
        s.toggle_expanded(1);
        assert_eq!(s.expanded_id, None);
        s.clear();
        assert!(s.entries.is_empty());
        s.follow_tail();
        assert_eq!(s.tail, 1);
    }
}
