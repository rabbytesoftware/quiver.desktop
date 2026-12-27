use super::{default_version, selector_for, ChannelFacts, InstalledRelease};
use crate::domain::ArrowDetail;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ChannelSelection {
    channels: Vec<ChannelFacts>,
    selected_channel: Option<String>,
    selected_version: Option<String>,
    not_listed: Option<InstalledRelease>,
}

impl ChannelSelection {
    pub fn of(detail: &ArrowDetail) -> Self {
        let channels: Vec<_> = detail.channels.iter().map(ChannelFacts::from).collect();
        let not_listed = InstalledRelease::not_listed_for(detail, &channels);
        let seeded = Self::seed(&detail.selector, channels);
        let Some(installed) = not_listed else {
            return seeded;
        };
        Self {
            selected_version: Some(installed.version.clone()),
            not_listed: Some(installed),
            ..seeded
        }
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
            not_listed: None,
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

    fn not_listed_in(
        &self,
        channel: &str,
    ) -> Option<&str> {
        let installed = self.not_listed.as_ref()?;
        let is_followed = installed.channel.as_deref() == Some(channel);
        is_followed.then_some(&installed.version)
    }

    pub fn versions(&self) -> Vec<&str> {
        let Some(channel) = self.selected_channel_entry() else {
            return Vec::new();
        };
        let listed = channel.members.iter().map(String::as_str);
        let installed = self.not_listed_in(&channel.name);
        installed.into_iter().chain(listed).collect()
    }

    pub fn selector(&self) -> Option<String> {
        let channel = self.selected_channel_entry()?;
        let version = self.selected_version.as_deref();
        let version = version.filter(|version| self.not_listed_in(&channel.name) != Some(version));
        selector_for(Some(channel), version)
    }

    pub fn select_channel(
        &mut self,
        name: &str,
    ) {
        self.selected_channel = Some(name.to_owned());
        let newest = || self.channels.iter().find(|c| c.name == name);
        let installed = self.not_listed_in(name).map(str::to_owned);
        self.selected_version = installed.or_else(|| newest().map(default_version));
    }

    pub fn select_version(
        &mut self,
        reference: &str,
    ) {
        self.selected_version = Some(reference.to_owned());
    }
}
