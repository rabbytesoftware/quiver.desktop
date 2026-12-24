use std::sync::Weak;

use quiver_arrow_host::WindowToHost;
use tokio::sync::mpsc::UnboundedReceiver;

use super::inner::Inner;
use super::WindowEvent;

pub(super) struct LastWords {
    pub inner: Weak<Inner>,
    pub namespace: String,
    pub from_page: UnboundedReceiver<WindowToHost>,
}

impl LastWords {
    pub async fn hear(mut self) {
        while let Some(message) = self.from_page.recv().await {
            if let WindowToHost::NotSaved { name } = message {
                self.tell_not_saved(name);
            }
        }
    }

    fn tell_not_saved(
        &self,
        name: String,
    ) {
        if let Some(inner) = self.inner.upgrade() {
            inner.state().emit(WindowEvent::NotSaved {
                namespace: self.namespace.clone(),
                name,
            });
        }
    }
}
