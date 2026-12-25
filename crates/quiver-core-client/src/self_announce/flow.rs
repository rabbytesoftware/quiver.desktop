use std::collections::HashMap;

use futures_util::future::join_all;
use serde::Deserialize;

use super::api::{call, fetch};
use super::namespace::{namespace_segment, with_selector};
use super::{AnnouncedRows, SelfAnnounceConfig, QUIVER_DESKTOP_NAMESPACE};
use crate::transport::Transport;
use crate::{answered, Error};

const STABLE_CHANNEL: &str = "stable";

/// What an announce did that the host may need to react to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnnounceOutcome {
    /// The row was adopted, so the catalog should be asked to re-read what it records.
    pub adopted: bool,
}

#[derive(Deserialize)]
struct ChannelList {
    channels: Vec<Channel>,
}

#[derive(Deserialize)]
struct Channel {
    name: String,
}

#[derive(Deserialize)]
struct ArrowItem {
    namespace: String,
    #[serde(default)]
    versions: Vec<ArrowVersion>,
}

#[derive(Deserialize)]
struct ArrowVersion {
    #[serde(rename = "ref")]
    reference: String,
    resolved_ref: Option<String>,
}

pub async fn announce_self(
    transport: &dyn Transport,
    config: &SelfAnnounceConfig,
    record: Option<&dyn AnnouncedRows>,
) -> AnnounceOutcome {
    let Some(known) = known_rows(transport).await else {
        return AnnounceOutcome::default();
    };
    let tag = config.build_tag.as_deref().filter(|t| !t.is_empty());
    let selector = selector_for(transport, config, tag).await;
    let wanted = with_selector(QUIVER_DESKTOP_NAMESPACE, &selector);
    let recorded = record.map(AnnouncedRows::list).unwrap_or_default();
    let kept = row_to_keep(&known, &recorded, &wanted);
    if kept.is_none() && !add_the_row(transport, record, &wanted).await {
        return AnnounceOutcome::default();
    }
    let own = kept.unwrap_or_else(|| wanted.clone());
    let has_that_tag = |tag: &str| known.get(&own).is_some_and(|resolved| resolved == tag);
    let to_adopt = tag.filter(|tag| own == wanted && !has_that_tag(tag));
    if let Some(tag) = to_adopt {
        if !adopt(transport, &own, tag).await {
            return AnnounceOutcome::default();
        }
    }
    if let Some(record) = record {
        forget_earlier_announces(transport, record, &known, &own).await;
    }
    AnnounceOutcome {
        adopted: to_adopt.is_some(),
    }
}

fn row_to_keep(
    known: &HashMap<String, String>,
    recorded: &[String],
    wanted: &str,
) -> Option<String> {
    let is_recorded = |row: &String| recorded.contains(row);
    let rank = |row: &&String| (is_recorded(row), *row != wanted, (*row).clone());
    known
        .keys()
        .filter(|row| !is_recorded(row) || *row == wanted)
        .min_by_key(rank)
        .cloned()
}

async fn add_the_row(
    transport: &dyn Transport,
    record: Option<&dyn AnnouncedRows>,
    wanted: &str,
) -> bool {
    if !register(transport, wanted).await {
        return false;
    }
    if let Some(record) = record.filter(|_| wanted != QUIVER_DESKTOP_NAMESPACE) {
        record.add(wanted);
    }
    true
}

async fn register(
    transport: &dyn Transport,
    identity: &str,
) -> bool {
    let path = format!("/v0/arrow/{}", namespace_segment(identity));
    match call(transport, "POST", &path, None).await {
        Ok(_) => true,
        Err(err) => {
            let reason = err.without_what_core_said();
            log::error!("core-store: failed to self-announce quiver.desktop: {reason}");
            false
        }
    }
}

/// The selector this build files itself under; empty (refless) only when nothing names one.
async fn selector_for(
    transport: &dyn Transport,
    config: &SelfAnnounceConfig,
    tag: Option<&str>,
) -> String {
    let channel = config.build_channel.trim();
    if tag.is_some() && channel.is_empty() {
        return STABLE_CHANNEL.to_string();
    }
    let listed = listed_channels(transport).await;
    if !channel.is_empty() {
        if listed
            .as_ref()
            .is_none_or(|l| l.iter().any(|c| c == channel))
        {
            return channel.to_string();
        }
        log::debug!(
            "core-store: quiver.desktop publishes no {channel} channel yet; announcing its default"
        );
    }
    if tag.is_some() {
        return STABLE_CHANNEL.to_string();
    }
    listed
        .and_then(|l| l.into_iter().next())
        .unwrap_or_default()
}

async fn listed_channels(transport: &dyn Transport) -> Option<Vec<String>> {
    let path = format!(
        "/v0/arrow/{}/channels",
        namespace_segment(QUIVER_DESKTOP_NAMESPACE)
    );
    match fetch::<ChannelList>(transport, &path).await {
        Ok(list) => Some(list.channels.into_iter().map(|c| c.name).collect()),
        Err(err) => {
            let reason = err.without_what_core_said();
            log::error!("core-store: no channels of quiver.desktop, announcing refless: {reason}");
            None
        }
    }
}

async fn adopt(
    transport: &dyn Transport,
    identity: &str,
    tag: &str,
) -> bool {
    let path = format!("/v0/arrow/{}/adopt", namespace_segment(identity));
    let body = serde_json::json!({ "resolved_ref": tag });
    match call(transport, "POST", &path, Some(body)).await {
        Ok(_) => true,
        Err(Error::Api {
            status: status @ (400 | 404),
            ..
        }) => {
            let reason = answered(status);
            log::debug!("core-store: {identity} stays registered without {tag}: {reason}");
            false
        }
        Err(err) => {
            let reason = err.without_what_core_said();
            log::error!("core-store: failed to adopt {tag} for {identity}: {reason}");
            false
        }
    }
}

async fn known_rows(transport: &dyn Transport) -> Option<HashMap<String, String>> {
    match fetch::<Option<Vec<ArrowItem>>>(transport, "/v0/arrow?user_installed=true").await {
        Ok(items) => {
            let rows = items
                .unwrap_or_default()
                .into_iter()
                .find(|item| item.namespace == QUIVER_DESKTOP_NAMESPACE)
                .map(|item| item.versions)
                .unwrap_or_default();
            Some(
                rows.into_iter()
                    .map(|v| {
                        (
                            with_selector(QUIVER_DESKTOP_NAMESPACE, &v.reference),
                            v.resolved_ref.unwrap_or_default(),
                        )
                    })
                    .collect(),
            )
        }
        Err(err) => {
            let reason = err.without_what_core_said();
            log::error!(
                "core-store: the catalog could not be listed, nothing is announced: {reason}"
            );
            None
        }
    }
}

async fn forget_earlier_announces(
    transport: &dyn Transport,
    record: &dyn AnnouncedRows,
    known: &HashMap<String, String>,
    current: &str,
) {
    let stale: Vec<String> = record
        .list()
        .into_iter()
        .filter(|identity| identity != current)
        .collect();
    join_all(stale.iter().map(|identity| async move {
        if !known.contains_key(identity) {
            record.drop_identity(identity);
            return;
        }
        let path = format!("/v0/arrow/{}", namespace_segment(identity));
        match call(transport, "DELETE", &path, None).await {
            Ok(_) | Err(Error::Api { status: 404, .. }) => record.drop_identity(identity),
            Err(err) => {
                let reason = err.without_what_core_said();
                log::error!(
                    "core-store: the stale row {identity} stays until the next announce: {reason}"
                );
            }
        }
    }))
    .await;
}
