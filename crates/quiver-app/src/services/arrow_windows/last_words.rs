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
            match message {
                WindowToHost::NotSaved { name } => self.tell_not_saved(name),
                WindowToHost::Gone => return,
                _ => {}
            }
        }
    }

    fn tell_not_saved(
        &self,
        name: Option<String>,
    ) {
        if let Some(inner) = self.inner.upgrade() {
            inner.not_saved(&self.namespace, name);
        }
    }
}
