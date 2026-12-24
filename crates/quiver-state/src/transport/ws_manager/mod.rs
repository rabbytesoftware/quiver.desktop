mod channel;
mod channels;
mod shared_stream;
mod subscription;

use std::sync::Arc;

use serde_json::{json, Value};

use self::channels::Channels;
use self::shared_stream::SharedStream;
use crate::core_api::CoreApi;

pub use self::subscription::Subscription;

pub type Callback = Arc<dyn Fn(&Value) + Send + Sync>;

pub fn reconnect_sentinel() -> Value {
    json!({ "reconnected": true })
}

pub fn is_reconnect_sentinel(data: &Value) -> bool {
    data.get("reconnected") == Some(&Value::Bool(true))
}

#[derive(Clone)]
pub struct WsManager {
    api: Arc<dyn CoreApi>,
    channels: Channels,
}

impl WsManager {
    pub fn new(api: Arc<dyn CoreApi>) -> Self {
        Self {
            api,
            channels: Channels::default(),
        }
    }

    pub fn subscribe(
        &self,
        endpoint: &str,
        callback: impl Fn(&Value) + Send + Sync + 'static,
    ) -> Subscription {
        let (listener, opened) = self.channels.join(endpoint, Arc::new(callback));
        if let Some(ended) = opened {
            let stream = SharedStream {
                api: self.api.clone(),
                channels: self.channels.clone(),
                endpoint: endpoint.to_owned(),
                channel: listener,
            };
            tokio::spawn(stream.run_until(ended));
        }
        Subscription {
            channels: self.channels.clone(),
            endpoint: endpoint.to_owned(),
            listener,
        }
    }
}

#[cfg(test)]
mod tests;
