//! One shared stream per endpoint, fanned out to subscribers, reconnecting with exponential
//! backoff and telling subscribers when it did (frames may have been dropped in between).

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{json, Value};
use tokio::sync::watch;

use super::backoff::Backoff;
use crate::core_api::{CoreApi, CoreStream, StreamEvent};

/// Delivered to every subscriber after a reconnect, in place of a frame.
pub fn reconnect_sentinel() -> Value {
    json!({ "reconnected": true })
}

pub fn is_reconnect_sentinel(data: &Value) -> bool {
    data.get("reconnected") == Some(&Value::Bool(true))
}

pub type Callback = Arc<dyn Fn(&Value) + Send + Sync>;

#[derive(Default)]
struct Subscribers {
    next_id: u64,
    list: Vec<(u64, Callback)>,
}

impl Subscribers {
    fn add(
        &mut self,
        callback: Callback,
    ) -> u64 {
        self.next_id += 1;
        self.list.push((self.next_id, callback));
        self.next_id
    }
}

struct Channel {
    subscribers: Arc<Mutex<Subscribers>>,
    cancel: watch::Sender<bool>,
}

type Channels = Arc<Mutex<HashMap<String, Channel>>>;

#[derive(Clone)]
pub struct WsManager {
    api: Arc<dyn CoreApi>,
    channels: Channels,
}

/// Dropping (or calling [`Subscription::unsubscribe`]) removes the callback; the last one out
/// closes the endpoint's stream.
pub struct Subscription {
    channels: Channels,
    endpoint: String,
    subscribers: Arc<Mutex<Subscribers>>,
    id: u64,
    done: bool,
}

impl Subscription {
    pub fn unsubscribe(mut self) {
        self.release();
    }

    fn release(&mut self) {
        if std::mem::replace(&mut self.done, true) {
            return;
        }
        let mut channels = lock(&self.channels);
        let mut subscribers = lock(&self.subscribers);
        subscribers.list.retain(|(id, _)| *id != self.id);
        if !subscribers.list.is_empty() {
            return;
        }
        let Some(open) = channels.get(&self.endpoint) else {
            return;
        };
        if Arc::ptr_eq(&open.subscribers, &self.subscribers) {
            open.cancel.send_replace(true);
            channels.remove(&self.endpoint);
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.release();
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl WsManager {
    pub fn new(api: Arc<dyn CoreApi>) -> Self {
        Self {
            api,
            channels: Arc::default(),
        }
    }

    pub fn subscribe(
        &self,
        endpoint: &str,
        callback: impl Fn(&Value) + Send + Sync + 'static,
    ) -> Subscription {
        let (subscription, channel) = self.join(endpoint, Arc::new(callback));
        if let Some(channel) = channel {
            tokio::spawn(channel);
        }
        subscription
    }

    fn join(
        &self,
        endpoint: &str,
        callback: Callback,
    ) -> (Subscription, Option<impl Future<Output = ()>>) {
        let mut channels = lock(&self.channels);
        let open = channels.get(endpoint).map(|open| open.subscribers.clone());
        let is_new = open.is_none();
        let subscribers = open.unwrap_or_default();
        let subscription = Subscription {
            channels: self.channels.clone(),
            endpoint: endpoint.to_string(),
            id: lock(&subscribers).add(callback),
            subscribers: subscribers.clone(),
            done: false,
        };
        let channel = is_new.then(|| {
            let (cancel, cancelled) = watch::channel(false);
            let opened = Channel {
                subscribers: subscribers.clone(),
                cancel,
            };
            channels.insert(endpoint.to_string(), opened);
            run_channel(
                self.api.clone(),
                endpoint.to_string(),
                subscribers,
                cancelled,
            )
        });
        (subscription, channel)
    }
}

fn dispatch(
    subscribers: &Mutex<Subscribers>,
    data: &Value,
) {
    let callbacks: Vec<Callback> = lock(subscribers)
        .list
        .iter()
        .map(|(_, cb)| cb.clone())
        .collect();
    for cb in callbacks {
        cb(data);
    }
}

fn has_subscribers(subscribers: &Mutex<Subscribers>) -> bool {
    !lock(subscribers).list.is_empty()
}

async fn open(
    api: &dyn CoreApi,
    endpoint: &str,
) -> Option<Box<dyn CoreStream>> {
    match api.open_stream(endpoint).await {
        Ok(stream) => Some(stream),
        Err(err) => {
            log::debug!("ws-manager: could not open {endpoint}: {err}");
            None
        }
    }
}

async fn deliver(
    mut stream: Box<dyn CoreStream>,
    subscribers: &Mutex<Subscribers>,
) {
    while let StreamEvent::Message(text) = stream.next().await {
        let parsed = serde_json::from_str::<Value>(&text).unwrap_or(Value::String(text));
        dispatch(subscribers, &parsed);
    }
}

async fn keep_open(
    api: &dyn CoreApi,
    endpoint: &str,
    subscribers: &Mutex<Subscribers>,
) {
    let mut backoff = Backoff::default();
    let mut opened = open(api, endpoint).await;
    while has_subscribers(subscribers) {
        if let Some(stream) = opened {
            backoff.reset();
            deliver(stream, subscribers).await;
        }
        backoff.wait().await;
        if !has_subscribers(subscribers) {
            return;
        }
        opened = open(api, endpoint).await;
        dispatch(subscribers, &reconnect_sentinel());
    }
}

async fn run_channel(
    api: Arc<dyn CoreApi>,
    endpoint: String,
    subscribers: Arc<Mutex<Subscribers>>,
    mut cancelled: watch::Receiver<bool>,
) {
    tokio::select! {
        () = keep_open(api.as_ref(), &endpoint, &subscribers) => {}
        _ = cancelled.changed() => {}
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::sync::mpsc;

    use super::*;
    use crate::core_api::FakeCoreApi;

    fn collector() -> (
        impl Fn(&Value) + Send + Sync + 'static,
        mpsc::UnboundedReceiver<Value>,
    ) {
        let (tx, rx) = mpsc::unbounded_channel();
        (move |v: &Value| drop(tx.send(v.clone())), rx)
    }

    #[tokio::test(start_paused = true)]
    async fn delivers_parsed_frames_to_every_subscriber_over_one_socket() {
        let api = FakeCoreApi::new();
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb1, mut rx1) = collector();
        let (cb2, mut rx2) = collector();
        let _s1 = ws.subscribe("/v0/arrow", cb1);
        let _s2 = ws.subscribe("/v0/arrow", cb2);
        api.wait_stream("/v0/arrow", 0)
            .await
            .send_text(r#"{"a":1}"#);
        assert_eq!(rx1.recv().await.unwrap(), json!({"a":1}));
        assert_eq!(rx2.recv().await.unwrap(), json!({"a":1}));
        assert_eq!(api.open_count("/v0/arrow"), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn a_channel_that_starts_at_once_already_has_its_listener() {
        let api = FakeCoreApi::new();
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb, mut rx) = collector();
        let (first, channel) = ws.join("/e", Arc::new(cb));
        assert!(has_subscribers(&first.subscribers));
        let (_second, no_channel) = ws.join("/e", Arc::new(|_: &Value| {}));
        assert!(no_channel.is_none(), "one socket an endpoint");
        tokio::spawn(channel.expect("a new channel"));
        api.wait_stream("/e", 0).await.send_text("1");
        assert_eq!(rx.recv().await.unwrap(), json!(1));
    }

    #[tokio::test(start_paused = true)]
    async fn passes_an_unparseable_frame_through_raw() {
        let api = FakeCoreApi::new();
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb, mut rx) = collector();
        let _s = ws.subscribe("/e", cb);
        api.wait_stream("/e", 0).await.send_text("not json");
        assert_eq!(rx.recv().await.unwrap(), json!("not json"));
    }

    #[tokio::test(start_paused = true)]
    async fn keeps_the_channel_open_while_subscribers_remain_and_closes_with_the_last() {
        let api = FakeCoreApi::new();
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb1, _rx1) = collector();
        let (cb2, mut rx2) = collector();
        let s1 = ws.subscribe("/e", cb1);
        let s2 = ws.subscribe("/e", cb2);
        let handle = api.wait_stream("/e", 0).await;
        s1.unsubscribe();
        handle.send_text("1");
        assert_eq!(rx2.recv().await.unwrap(), json!(1));
        s2.unsubscribe();
        tokio::task::yield_now().await;
        tokio::task::yield_now().await;
        assert!(handle.is_dropped());
    }

    #[tokio::test(start_paused = true)]
    async fn announces_a_reconnect_with_the_sentinel() {
        let api = FakeCoreApi::new();
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb, mut rx) = collector();
        let _s = ws.subscribe("/e", cb);
        api.wait_stream("/e", 0).await.close(None);
        let sentinel = rx.recv().await.unwrap();
        assert!(is_reconnect_sentinel(&sentinel));
        assert_eq!(api.open_count("/e"), 2);
        assert!(!is_reconnect_sentinel(&json!({"reconnected": 1})));
        assert!(!is_reconnect_sentinel(&json!("x")));
    }

    #[tokio::test(start_paused = true)]
    async fn backs_off_exponentially_across_failures_and_resets_after_a_successful_open() {
        let api = FakeCoreApi::new();
        api.fail_opens("/e", 3);
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb, mut rx) = collector();
        let start = tokio::time::Instant::now();
        let _s = ws.subscribe("/e", cb);
        // First open fails at t=0; retries at +1s, +2s (failing), then +4s succeeds.
        assert!(is_reconnect_sentinel(&rx.recv().await.unwrap())); // retry 1 (t=1s, fails)
        assert!(is_reconnect_sentinel(&rx.recv().await.unwrap())); // retry 2 (t=3s, fails)
        assert_eq!(start.elapsed(), Duration::from_secs(3));
        assert!(is_reconnect_sentinel(&rx.recv().await.unwrap())); // retry 3 (t=7s, opens)
        assert_eq!(start.elapsed(), Duration::from_secs(7));
        // Opened: backoff is reset, so the next drop reconnects after 1s again.
        let handle = api.wait_stream("/e", 3).await;
        let before = tokio::time::Instant::now();
        handle.close(None);
        assert!(is_reconnect_sentinel(&rx.recv().await.unwrap()));
        assert_eq!(before.elapsed(), Duration::from_secs(1));
    }

    #[tokio::test(start_paused = true)]
    async fn does_not_resurrect_a_socket_nobody_listens_to() {
        let api = FakeCoreApi::new();
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb, _rx) = collector();
        let s = ws.subscribe("/e", cb);
        let handle = api.wait_stream("/e", 0).await;
        handle.close(None);
        s.unsubscribe();
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert_eq!(api.open_count("/e"), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn a_fresh_resubscription_survives_a_stale_unsubscribe() {
        let api = FakeCoreApi::new();
        let ws = WsManager::new(Arc::new(api.clone()));
        let (cb1, _rx1) = collector();
        let s1 = ws.subscribe("/e", cb1);
        api.wait_stream("/e", 0).await;
        // Simulate the stale handle: a subscription whose channel was replaced.
        let stale = Subscription {
            channels: ws.channels.clone(),
            endpoint: "/e".into(),
            subscribers: Arc::default(),
            id: 1,
            done: false,
        };
        stale.unsubscribe();
        assert!(lock(&ws.channels).contains_key("/e"));
        drop(s1);
        assert!(!lock(&ws.channels).contains_key("/e"));
    }
}
