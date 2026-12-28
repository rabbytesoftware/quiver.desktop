mod config_ask;
mod config_queue;
mod patched;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};

use self::config_ask::ConfigAsk;
use self::config_queue::ConfigQueue;
use super::ConfigView;
use crate::core_api::CoreApi;
use crate::Error;

pub use self::patched::{refusal_in, Patched};

pub struct ConfigQueues {
    api: Arc<dyn CoreApi>,
    runtime: Handle,
    by_host: Mutex<HashMap<String, mpsc::UnboundedSender<ConfigAsk>>>,
}

impl ConfigQueues {
    pub fn new(
        api: Arc<dyn CoreApi>,
        runtime: Handle,
    ) -> Self {
        Self {
            api,
            runtime,
            by_host: Mutex::default(),
        }
    }

    pub fn read(
        &self,
        host: &str,
    ) -> oneshot::Receiver<crate::Result<ConfigView>> {
        let (answer, asked) = oneshot::channel();
        self.queue(host, ConfigAsk::Read(answer));
        asked
    }

    pub fn patch(
        &self,
        host: &str,
        patch: Value,
    ) -> oneshot::Receiver<Patched> {
        let (answer, asked) = oneshot::channel();
        self.queue(host, ConfigAsk::Patch(patch, answer));
        asked
    }

    fn queue(
        &self,
        host: &str,
        ask: ConfigAsk,
    ) {
        let mut queues = self.by_host.lock().unwrap_or_else(PoisonError::into_inner);
        let queue = queues
            .entry(host.to_owned())
            .or_insert_with(|| self.open(host));
        if queue.send(ask).is_err() {
            log::error!("settings: nobody works off the queue of {host}");
        }
    }

    fn open(
        &self,
        host: &str,
    ) -> mpsc::UnboundedSender<ConfigAsk> {
        let (queue, asks) = mpsc::unbounded_channel();
        let worker = ConfigQueue {
            host: host.to_owned(),
            api: Arc::clone(&self.api),
        };
        self.runtime.spawn(worker.work_off(asks));
        queue
    }
}

pub async fn answer_of<T>(asked: oneshot::Receiver<crate::Result<T>>) -> crate::Result<T> {
    asked
        .await
        .unwrap_or_else(|error| Err(Error::Backend(error.to_string())))
}

#[cfg(test)]
mod tests;
