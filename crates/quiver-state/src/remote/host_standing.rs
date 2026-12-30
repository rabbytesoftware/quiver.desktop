use crate::domain::ConnectionStatus;
use crate::i18n::{en::remote, Key};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostStanding {
    Connected,
    Connecting,
    Unreachable,
    NotConnected,
}

impl HostStanding {
    pub(super) fn of(status: Option<ConnectionStatus>) -> Self {
        match status {
            Some(ConnectionStatus::Ready) => Self::Connected,
            Some(ConnectionStatus::Starting) => Self::Connecting,
            Some(ConnectionStatus::Disconnected) => Self::Unreachable,
            None => Self::NotConnected,
        }
    }

    pub fn label(self) -> Key {
        match self {
            Self::Connected => remote::STATUS_READY,
            Self::Connecting => remote::STATUS_STARTING,
            Self::Unreachable => remote::STATUS_UNREACHABLE,
            Self::NotConnected => remote::STATUS_NOT_CONNECTED,
        }
    }

    pub(super) fn can_be_dialled(self) -> bool {
        matches!(self, Self::Unreachable | Self::NotConnected)
    }
}
