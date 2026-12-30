use tokio::sync::oneshot;

use super::Callback;

pub(super) struct Channel {
    pub(super) id: u64,
    pub(super) listeners: Vec<(u64, Callback)>,
    _ends_when_dropped: oneshot::Sender<()>,
}

impl Channel {
    pub(super) fn opened_by(
        listener: u64,
        callback: Callback,
    ) -> (Self, oneshot::Receiver<()>) {
        let (open, ended) = oneshot::channel();
        let channel = Self {
            id: listener,
            listeners: vec![(listener, callback)],
            _ends_when_dropped: open,
        };
        (channel, ended)
    }
}
