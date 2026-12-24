use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::watch;

use super::Tried;

type ArrowOfHost = (String, String);

#[derive(Clone, Default)]
pub(super) struct Clicks {
    last: Arc<Mutex<BTreeMap<ArrowOfHost, watch::Sender<Tried>>>>,
}

impl Clicks {
    pub(super) fn click(
        &self,
        host: &str,
        arrow: &str,
        tried: &Tried,
    ) -> watch::Receiver<Tried> {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let click = last
            .entry((host.into(), arrow.into()))
            .or_insert_with(|| watch::Sender::new(tried.clone()));
        click.send_replace(tried.clone());
        click.subscribe()
    }
}
