use std::sync::Arc;

use super::Sight;
use crate::bridge::WsBridgeManager;
use crate::local::LocalConfig;
use crate::self_announce::SelfAnnounce;
use crate::stores::{SecretStore, SettingsStore};
use crate::types::EventSink;

pub struct ManagerDeps {
    pub local: LocalConfig,
    pub settings: Arc<dyn SettingsStore>,
    pub secrets: Arc<dyn SecretStore>,
    pub events: Arc<dyn EventSink>,
    pub bridge: Arc<WsBridgeManager>,
    pub self_announce: Option<Arc<dyn SelfAnnounce>>,
    pub is_seen: Sight,
}
