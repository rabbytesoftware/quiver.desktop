use futures_util::StreamExt;
use serde_json::Value;
use tokio_tungstenite::tungstenite::Message;

use crate::support::daemon::{enc, Daemon};
use crate::support::events::core_events::open;
use crate::support::events::wait::{within, SHORT};

pub async fn until_printed(
    core: &Daemon,
    identity: &str,
    text: &str,
) {
    let what = format!("{identity} to print {text:?}");
    within(&what, SHORT, printed(core, identity, text)).await;
}

async fn printed(
    core: &Daemon,
    identity: &str,
    text: &str,
) {
    let path = format!("/v0/runtime/{}/output", enc(identity));
    let mut channel = open(core, &path).await.expect("the output channel");
    let mut seen = String::new();
    while let Some(Ok(message)) = channel.next().await {
        let Message::Text(message) = message else {
            continue;
        };
        let event: Value = serde_json::from_str(&message).expect("an event of the output");
        seen.push_str(event["text"].as_str().unwrap_or_default());
        if seen.contains(text) {
            return;
        }
    }
    panic!("{identity} ended without printing {text:?}, only {seen:?}");
}
