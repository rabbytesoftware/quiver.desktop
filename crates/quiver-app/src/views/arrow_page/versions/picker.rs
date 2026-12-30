use quiver_state::arrow_details::channel::ChannelSelection;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionPicker {
    Channel,
    Version,
}

impl VersionPicker {
    pub fn change(
        self,
        picked: &mut ChannelSelection,
        value: &str,
    ) {
        match self {
            Self::Channel => picked.select_channel(value),
            Self::Version => picked.select_version(value),
        }
    }

    pub(super) fn id_in(
        self,
        place: &str,
    ) -> String {
        match self {
            Self::Channel => format!("{place}.channel"),
            Self::Version => format!("{place}.version"),
        }
    }

    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Channel => "channel",
            Self::Version => "version",
        }
    }
}
