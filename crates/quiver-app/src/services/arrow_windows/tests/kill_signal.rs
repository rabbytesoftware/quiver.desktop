use tokio::sync::oneshot;

pub(super) struct KillSignal(pub Option<oneshot::Sender<()>>);

impl Drop for KillSignal {
    fn drop(&mut self) {
        if let Some(tx) = self.0.take() {
            let _ = tx.send(());
        }
    }
}
