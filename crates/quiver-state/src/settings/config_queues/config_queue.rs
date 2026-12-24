use std::sync::Arc;

use tokio::sync::mpsc;

use super::config_ask::ConfigAsk;
use crate::core_api::{CoreApi, PinnedApi};
use crate::settings::engine_io::{load_config, patch_and_reload};
use crate::Error;

pub(super) struct ConfigQueue {
    pub host: String,
    pub api: Arc<dyn CoreApi>,
}

impl ConfigQueue {
    pub async fn work_off(
        self,
        mut asks: mpsc::UnboundedReceiver<ConfigAsk>,
    ) {
        while let Some(ask) = asks.recv().await {
            let pinned = self.api.pin().await;
            let is_heard = match pinned.host == self.host {
                true => put_to(&pinned, ask).await,
                false => ask.turn_down(&Error::HostChanged),
            };
            if !is_heard {
                log::debug!(
                    "settings: nobody waits for an answer of {} any more",
                    self.host
                );
            }
        }
    }
}

async fn put_to(
    core: &PinnedApi,
    ask: ConfigAsk,
) -> bool {
    match ask {
        ConfigAsk::Read(answer) => answer.send(load_config(core.api.as_ref()).await).is_ok(),
        ConfigAsk::Patch(patch, answer) => {
            let patched = patch_and_reload(core.raw.as_ref(), core.api.as_ref(), &patch).await;
            answer.send(patched).is_ok()
        }
    }
}
