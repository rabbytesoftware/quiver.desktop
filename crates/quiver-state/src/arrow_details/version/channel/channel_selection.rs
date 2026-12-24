use super::{default_version, selector_for, ChannelFacts};
use crate::domain::ArrowDetail;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ChannelSelection {
    channels: Vec<ChannelFacts>,
    selected_channel: Option<String>,
    selected_version: Option<String>,
}

impl ChannelSelection {
    pub fn of(detail: &ArrowDetail) -> Self {
        let channels = detail.channels.iter().map(ChannelFacts::from).collect();
        Self::seed(&detail.selector, channels)
    }

    pub fn seed(
        selector: &str,
        channels: Vec<ChannelFacts>,
    ) -> Self {
        let (channel, version) = if let Some(named) = channels.iter().find(|c| c.name == selector) {
            (Some(named.name.clone()), Some(default_version(named)))
        } else if let Some(listing) = channels
            .iter()
            .find(|c| c.members.iter().any(|m| m == selector))
        {
            (Some(listing.name.clone()), Some(selector.to_owned()))
        } else {
            (None, None)
        };
        Self {
            channels,
            selected_channel: channel,
            selected_version: version,
        }
    }

    pub fn channels(&self) -> &[ChannelFacts] {
        &self.channels
    }

    pub fn selected_channel(&self) -> Option<&str> {
        self.selected_channel.as_deref()
    }

    pub fn selected_version(&self) -> Option<&str> {
        self.selected_version.as_deref()
    }

    pub fn selected_channel_entry(&self) -> Option<&ChannelFacts> {
        let name = self.selected_channel.as_deref()?;
        self.channels.iter().find(|c| c.name == name)
    }

    pub fn selector(&self) -> Option<String> {
        selector_for(
            self.selected_channel_entry(),
            self.selected_version.as_deref(),
        )
    }

    pub fn select_channel(
        &mut self,
        name: &str,
    ) {
        self.selected_channel = Some(name.to_owned());
        self.selected_version = self
            .channels
            .iter()
            .find(|c| c.name == name)
            .map(default_version);
    }

    pub fn select_version(
        &mut self,
        reference: &str,
    ) {
        self.selected_version = Some(reference.to_owned());
    }
}
