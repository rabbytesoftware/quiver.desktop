use std::sync::mpsc;

use tokio::sync::oneshot;

use super::*;

pub(super) struct Question {
    pub(super) is_open: oneshot::Receiver<()>,
    pub(super) answer: mpsc::Sender<()>,
}

pub(super) fn next_question(secrets: &MemorySecrets) -> Question {
    let (open, is_open) = oneshot::channel();
    let (answer, answered) = mpsc::channel();
    secrets.before_next_use(move || {
        open.send(()).unwrap();
        answered.recv().ok();
    });
    Question { is_open, answer }
}
