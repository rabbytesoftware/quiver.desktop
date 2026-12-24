use std::sync::Arc;

use tokio::sync::mpsc;

use super::config_ask::ConfigAsk;
use crate::core_api::{CoreApi, PinnedApi};
use crate::settings::engine_io::{load_config, patch_and_reload};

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
            if pinned.host != self.host {
                log::info!("settings: what {} was asked is dropped", self.host);
                continue;
            }
            put_to(&pinned, ask).await;
        }
    }
}

async fn put_to(
    core: &PinnedApi,
    ask: ConfigAsk,
) {
    let is_heard = match ask {
        ConfigAsk::Read(answer) => answer.send(load_config(core.api.as_ref()).await).is_ok(),
        ConfigAsk::Patch(patch, answer) => {
            let patched = patch_and_reload(core.raw.as_ref(), core.api.as_ref(), &patch).await;
            answer.send(patched).is_ok()
        }
    };
    if !is_heard {
        log::debug!("settings: nobody waits for the answer about the config any more");
    }
}
