use super::{ChannelFacts, ChannelKind};
use crate::domain::ArrowDetail;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct InstalledRelease {
    pub channel: Option<String>,
    pub version: String,
}

fn lists(
    channel: &ChannelFacts,
    version: &str,
) -> bool {
    channel.members.iter().any(|member| member == version)
}

impl InstalledRelease {
    pub fn not_listed_for(
        detail: &ArrowDetail,
        channels: &[ChannelFacts],
    ) -> Option<Self> {
        let version = detail.resolved_ref.clone();
        if !detail.state.is_installed() || version.is_empty() {
            return None;
        }
        let selector = &detail.selector;
        let followed = channels.iter().find(|channel| channel.name == *selector);
        let is_known = match followed {
            Some(channel) => channel.kind == ChannelKind::Pointer || lists(channel, &version),
            None => channels.iter().any(|channel| lists(channel, selector)),
        };
        (!is_known).then(|| Self {
            channel: followed.map(|channel| channel.name.clone()),
            version,
        })
    }
}
