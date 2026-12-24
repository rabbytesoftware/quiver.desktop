use std::collections::BTreeMap;
use std::path::PathBuf;

pub(super) type Answer = Box<dyn FnOnce(Option<PathBuf>)>;

#[derive(Default)]
pub(super) struct Unanswered {
    last: u64,
    waiting: BTreeMap<u64, Answer>,
}

impl Unanswered {
    pub fn next(&self) -> u64 {
        self.last + 1
    }

    pub fn keep(
        &mut self,
        download: u64,
        answer: Answer,
    ) {
        self.last = download;
        self.waiting.insert(download, answer);
    }

    pub fn take(
        &mut self,
        download: u64,
    ) -> Option<Answer> {
        self.waiting.remove(&download)
    }

    pub fn take_all(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.waiting).into_values().collect()
    }
}
