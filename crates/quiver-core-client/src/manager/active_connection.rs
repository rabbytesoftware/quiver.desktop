use std::sync::Arc;

use crate::transport::Transport;

#[derive(Clone)]
pub struct ActiveConnection {
    pub id: String,
    pub transport: Arc<dyn Transport>,
}
