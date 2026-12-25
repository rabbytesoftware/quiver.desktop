use serde::Deserialize;

use super::Channel;

#[derive(Deserialize)]
pub(super) struct ChannelList {
    pub(super) channels: Vec<Channel>,
}
