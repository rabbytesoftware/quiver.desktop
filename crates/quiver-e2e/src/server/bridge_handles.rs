use tokio::sync::watch;

use crate::signals::Signals;

#[derive(Clone)]
pub struct BridgeHandles {
    pub signals: Signals,
    pub frames: watch::Sender<u64>,
    pub states: watch::Sender<u64>,
}

impl BridgeHandles {
    pub fn new() -> Self {
        Self {
            signals: Signals::default(),
            frames: watch::channel(0).0,
            states: watch::channel(1).0,
        }
    }
}

impl Default for BridgeHandles {
    fn default() -> Self {
        Self::new()
    }
}
