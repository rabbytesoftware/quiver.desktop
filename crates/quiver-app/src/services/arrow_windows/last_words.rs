use std::sync::Weak;

use quiver_arrow_host::WindowToHost;
use tokio::sync::mpsc::UnboundedReceiver;

use super::inner::Inner;

pub(super) struct LastWords {
    pub inner: Weak<Inner>,
    pub namespace: String,
    pub from_page: UnboundedReceiver<WindowToHost>,
}

impl LastWords {
    pub async fn hear(mut self) {
        while let Some(message) = self.from_page.recv().await {
            let WindowToHost::NotSaved { name } = message else {
                continue;
            };
            if let Some(inner) = self.inner.upgrade() {
                inner.not_saved(&self.namespace, name);
            }
        }
    }
}
