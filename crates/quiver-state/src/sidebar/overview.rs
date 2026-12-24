mod crossing_slide;
mod crossing_stage;
mod host_ask;
mod host_crossing;
mod host_slide;
mod host_swipe;
mod host_tab;
mod list_rest;
mod overview_event;
mod overview_pull;
mod pull_step;
mod swipe_step;
mod switch_answer;
mod wheel_phase;
mod wheel_sample;

use crate::connection::ConnectionState;
use crate::domain::ConnectionStatus;
use crate::settings::RemoteControl;

pub use crossing_slide::CrossingSlide;
pub use crossing_stage::CrossingStage;
pub use host_ask::HostAsk;
pub use host_crossing::HostCrossing;
pub use host_slide::HostSlide;
pub use host_swipe::HostSwipe;
pub use host_tab::HostTab;
pub use list_rest::ListRest;
pub use overview_event::OverviewEvent;
pub use overview_pull::OverviewPull;
pub use pull_step::PullStep;
pub use swipe_step::SwipeStep;
pub use switch_answer::SwitchAnswer;
pub use wheel_phase::WheelPhase;
pub use wheel_sample::{WheelSample, WHEEL_RESTS_AFTER};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overview {
    #[default]
    Closed,
    Open,
}

impl Overview {
    pub fn is_open(self) -> bool {
        self == Self::Open
    }

    pub fn after(
        self,
        event: OverviewEvent,
        remote: RemoteControl,
    ) -> Self {
        if !remote.is_on() {
            return Self::Closed;
        }
        match (event, self) {
            (OverviewEvent::HostButton, Self::Closed) | (OverviewEvent::PulledDown, _) => {
                Self::Open
            }
            (OverviewEvent::SearchTyped, unchanged) => unchanged,
            (OverviewEvent::HostButton, Self::Open)
            | (
                OverviewEvent::PushedUp
                | OverviewEvent::Back
                | OverviewEvent::PageClicked
                | OverviewEvent::Escape
                | OverviewEvent::Navigated
                | OverviewEvent::SidebarHidden
                | OverviewEvent::RemoteTurnedOff,
                _,
            ) => Self::Closed,
        }
    }
}

pub fn host_tabs(
    connections: &ConnectionState,
    crossing: &HostCrossing,
    status: ConnectionStatus,
    remote: RemoteControl,
) -> Vec<HostTab> {
    if !remote.is_on() {
        return Vec::new();
    }
    let (shown, status) = match crossing.is_under_way() {
        true => (crossing.shown(), ConnectionStatus::Starting),
        false => (connections.active_id.as_str(), status),
    };
    connections
        .connections
        .iter()
        .map(|connection| HostTab {
            id: connection.id.clone(),
            name: connection.name.clone(),
            kind: connection.kind,
            status: (connection.id == shown).then_some(status),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{local_connection, ConnectionConfig, ConnectionKind};
    use Overview::{Closed, Open};

    #[test]
    fn what_opens_and_closes_the_overview() {
        for (event, from_closed, from_open) in [
            (OverviewEvent::HostButton, Open, Closed),
            (OverviewEvent::PulledDown, Open, Open),
            (OverviewEvent::PushedUp, Closed, Closed),
            (OverviewEvent::Back, Closed, Closed),
            (OverviewEvent::PageClicked, Closed, Closed),
            (OverviewEvent::Escape, Closed, Closed),
            (OverviewEvent::Navigated, Closed, Closed),
            (OverviewEvent::SearchTyped, Closed, Open),
            (OverviewEvent::SidebarHidden, Closed, Closed),
            (OverviewEvent::RemoteTurnedOff, Closed, Closed),
        ] {
            let after = |from: Overview| from.after(event, RemoteControl::On);
            assert_eq!(
                (after(Closed), after(Open)),
                (from_closed, from_open),
                "{event:?}"
            );
            assert_eq!(Open.after(event, RemoteControl::Off), Closed, "{event:?}");
        }
    }

    #[test]
    fn hosts_show_only_with_remote_control_on() {
        let lab = ConnectionConfig {
            id: "lab".into(),
            name: "Home Lab".into(),
            kind: ConnectionKind::Remote,
            url: Some("http://10.0.1.8:7420".into()),
            api_version: "v0".into(),
        };
        let connections = ConnectionState {
            connections: vec![local_connection(), lab],
            active_id: "lab".into(),
        };
        let tab = |id: &str, name: &str, kind, status| HostTab {
            id: id.into(),
            name: name.into(),
            kind,
            status,
        };
        let mut crossing = HostCrossing::on("lab");
        let shown = |crossing: &HostCrossing, remote| {
            host_tabs(&connections, crossing, ConnectionStatus::Ready, remote)
        };
        assert_eq!(
            shown(&crossing, RemoteControl::On),
            [
                tab("local", "Local", ConnectionKind::Local, None),
                tab(
                    "lab",
                    "Home Lab",
                    ConnectionKind::Remote,
                    Some(ConnectionStatus::Ready)
                ),
            ]
        );
        assert_eq!(shown(&crossing, RemoteControl::Off), []);
        assert!(crossing.chosen("local", ConnectionStatus::Ready).is_some());
        let marked: Vec<_> = shown(&crossing, RemoteControl::On)
            .into_iter()
            .map(|tab| tab.status)
            .collect();
        assert_eq!(marked, [Some(ConnectionStatus::Starting), None]);
    }
}
