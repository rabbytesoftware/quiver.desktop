use super::ChannelKind;
use crate::domain::{self, ArrowChannel};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChannelFacts {
    pub name: String,
    pub kind: ChannelKind,
    pub latest: String,
    pub members: Vec<String>,
}

impl From<&ArrowChannel> for ChannelFacts {
    fn from(channel: &ArrowChannel) -> Self {
        let kind = match channel.kind {
            domain::ChannelKind::Ordered => ChannelKind::Ordered,
            domain::ChannelKind::Pointer => ChannelKind::Pointer,
        };
        Self {
            name: channel.name.clone(),
            kind,
            latest: channel.latest.clone(),
            members: channel.members.clone().unwrap_or_default(),
        }
    }
}
