use tokio::sync::watch::Receiver;

pub(super) struct Changes {
    pub status: Receiver<u64>,
    pub host: Receiver<u64>,
    pub arrows: Receiver<u64>,
    pub queries: Receiver<u64>,
}

impl Changes {
    pub(super) async fn next(&mut self) -> bool {
        let changed = tokio::select! {
            changed = self.status.changed() => changed,
            changed = self.host.changed() => changed,
            changed = self.arrows.changed() => changed,
            changed = self.queries.changed() => changed,
        };
        changed.is_ok()
    }
}
