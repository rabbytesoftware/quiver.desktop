use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

const ROOM: usize = 1024;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Batch {
    pub lines: Vec<String>,
    pub missing: usize,
}

#[derive(Default)]
struct Waiting {
    batch: Batch,
    being_written: bool,
}

impl Waiting {
    fn is_settled(&self) -> bool {
        self.batch.lines.is_empty() && !self.being_written
    }
}

#[derive(Default)]
pub(super) struct WaitingLines {
    waiting: Mutex<Waiting>,
    changed: Condvar,
}

impl WaitingLines {
    pub fn add(
        &self,
        line: String,
    ) {
        let mut waiting = self.lock();
        if waiting.batch.lines.len() == ROOM {
            waiting.batch.missing += 1;
            return;
        }
        waiting.batch.lines.push(line);
        self.changed.notify_all();
    }

    pub fn take(&self) -> Batch {
        let mut waiting = self
            .changed
            .wait_while(self.lock(), |waiting| waiting.batch.lines.is_empty())
            .unwrap_or_else(PoisonError::into_inner);
        waiting.being_written = true;
        std::mem::take(&mut waiting.batch)
    }

    pub fn written(
        &self,
        missing: usize,
    ) {
        let mut waiting = self.lock();
        waiting.being_written = false;
        waiting.batch.missing += missing;
        self.changed.notify_all();
    }

    pub fn settle(
        &self,
        within: Duration,
    ) {
        drop(
            self.changed
                .wait_timeout_while(self.lock(), within, |waiting| !waiting.is_settled()),
        );
    }

    fn lock(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn numbered(count: usize) -> Vec<String> {
        (0..count).map(|number| number.to_string()).collect()
    }

    #[test]
    fn lines_beyond_the_room_are_counted_and_not_kept() {
        let waiting = WaitingLines::default();
        for line in numbered(ROOM + 3) {
            waiting.add(line);
        }
        let wanted = Batch {
            lines: numbered(ROOM),
            missing: 3,
        };
        assert_eq!(waiting.take(), wanted);
    }

    #[test]
    fn lines_that_did_not_reach_the_file_are_told_with_the_next_ones() {
        let waiting = WaitingLines::default();
        waiting.add("first".to_owned());
        waiting.take();
        waiting.written(1);
        waiting.add("second".to_owned());
        let wanted = Batch {
            lines: vec!["second".to_owned()],
            missing: 1,
        };
        assert_eq!(waiting.take(), wanted);
    }

    #[test]
    fn it_is_settled_only_when_the_last_line_was_written() {
        let waiting = WaitingLines::default();
        assert!(waiting.lock().is_settled());
        waiting.add("line".to_owned());
        assert!(!waiting.lock().is_settled());
        waiting.take();
        assert!(!waiting.lock().is_settled());
        waiting.written(0);
        assert!(waiting.lock().is_settled());
    }

    #[test]
    fn settling_ends_when_another_thread_wrote_the_lines() {
        let waiting = Arc::new(WaitingLines::default());
        waiting.add("line".to_owned());
        let of_writer = waiting.clone();
        let writer = std::thread::spawn(move || {
            of_writer.take();
            of_writer.written(0);
        });
        waiting.settle(Duration::MAX);
        assert!(waiting.lock().is_settled());
        writer.join().unwrap();
    }

    #[test]
    fn settling_gives_up_when_nobody_writes() {
        let waiting = WaitingLines::default();
        waiting.add("line".to_owned());
        waiting.settle(Duration::ZERO);
        assert!(!waiting.lock().is_settled());
    }
}
