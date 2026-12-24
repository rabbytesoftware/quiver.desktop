use quiver_state::domain::{ConnectionKind, ConnectionStatus};
use quiver_ui::{HostStatus, IconName};

pub(in crate::views) fn icon_of(kind: ConnectionKind) -> IconName {
    match kind {
        ConnectionKind::Local => IconName::Desktop,
        ConnectionKind::Remote => IconName::Cloud,
    }
}

pub(super) fn status_of(status: ConnectionStatus) -> HostStatus {
    match status {
        ConnectionStatus::Ready => HostStatus::Ready,
        ConnectionStatus::Starting => HostStatus::Starting,
        ConnectionStatus::Disconnected => HostStatus::Offline,
    }
}

pub(super) fn said(status: ConnectionStatus) -> &'static str {
    match status {
        ConnectionStatus::Ready => "ready",
        ConnectionStatus::Starting => "starting",
        ConnectionStatus::Disconnected => "disconnected",
    }
}
