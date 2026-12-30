use super::address_problem::AddressProblem;
use super::host_command::HostCommand;
use super::host_standing::HostStanding;
use crate::connection::ConnectionState;
use crate::domain::{ConnectionConfig, ConnectionKind, ConnectionStatus};
use crate::sidebar::HostCrossing;

const SCHEMES: [&str; 2] = ["https://", "http://"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostRow {
    pub id: String,
    pub name: String,
    pub kind: ConnectionKind,
    pub address: Option<String>,
    pub standing: HostStanding,
    pub problem: Option<AddressProblem>,
}

impl HostRow {
    pub fn can_switch(&self) -> bool {
        self.standing.can_be_dialled()
    }

    pub fn is_remote(&self) -> bool {
        self.kind == ConnectionKind::Remote
    }

    pub fn commands(&self) -> Vec<HostCommand> {
        let mut commands = Vec::new();
        if self.can_switch() {
            commands.push(HostCommand::SwitchTo);
        }
        if self.is_remote() {
            commands.extend([HostCommand::Rename, HostCommand::Remove]);
        }
        commands
    }
}

fn address(host: &ConnectionConfig) -> Option<String> {
    let url = host.url.as_deref()?;
    let bare = SCHEMES.iter().find_map(|scheme| url.strip_prefix(scheme));
    Some(bare.unwrap_or(url).to_owned())
}

pub fn host_rows(
    hosts: &ConnectionState,
    crossing: &HostCrossing,
    status: ConnectionStatus,
    problem: Option<&AddressProblem>,
) -> Vec<HostRow> {
    let (shown, status) = crossing.host_and_status(&hosts.active_id, status);
    let row = |host: &ConnectionConfig| {
        let standing = HostStanding::of((host.id == shown).then_some(status));
        let is_lost = standing == HostStanding::Unreachable;
        HostRow {
            id: host.id.clone(),
            name: host.name.clone(),
            kind: host.kind,
            address: address(host),
            standing,
            problem: problem.filter(|_| is_lost).cloned(),
        }
    };
    hosts.connections.iter().map(row).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::local_connection;
    use HostCommand::{Remove, Rename, SwitchTo};

    const LAB: &str = "lab";

    fn hosts() -> ConnectionState {
        let lab = ConnectionConfig {
            id: LAB.into(),
            name: "Home Lab".into(),
            kind: ConnectionKind::Remote,
            url: Some("https://lab:7420".into()),
            api_version: "v0".into(),
        };
        ConnectionState {
            connections: vec![local_connection(), lab],
            active_id: LAB.into(),
        }
    }

    fn on_lab(
        status: ConnectionStatus,
        problem: Option<&AddressProblem>,
    ) -> Vec<HostRow> {
        host_rows(&hosts(), &HostCrossing::on(LAB), status, problem)
    }

    #[test]
    fn only_the_host_in_use_has_the_status_of_the_connection() {
        for (status, standing) in [
            (ConnectionStatus::Ready, HostStanding::Connected),
            (ConnectionStatus::Starting, HostStanding::Connecting),
            (ConnectionStatus::Disconnected, HostStanding::Unreachable),
        ] {
            let lab = HostRow {
                id: LAB.into(),
                name: "Home Lab".into(),
                kind: ConnectionKind::Remote,
                address: Some("lab:7420".into()),
                standing,
                problem: None,
            };
            let rows = on_lab(status, None);
            assert_eq!(rows[0].standing, HostStanding::NotConnected);
            assert_eq!(rows[1], lab, "{status:?}");
        }
    }

    #[test]
    fn a_host_is_connecting_from_the_moment_it_is_chosen() {
        let mut crossing = HostCrossing::on(LAB);
        let asked = crossing.chosen("local", ConnectionStatus::Ready);
        assert!(asked.is_some());
        let rows = host_rows(&hosts(), &crossing, ConnectionStatus::Ready, None);
        let standings = rows.iter().map(|row| row.standing).collect::<Vec<_>>();
        let wanted = [HostStanding::Connecting, HostStanding::NotConnected];
        assert_eq!(standings, wanted);
    }

    #[test]
    fn what_can_be_done_with_a_host() {
        let commands = |status| {
            let rows = on_lab(status, None);
            rows.iter().map(HostRow::commands).collect::<Vec<_>>()
        };
        for status in [ConnectionStatus::Ready, ConnectionStatus::Starting] {
            assert_eq!(commands(status), [vec![SwitchTo], vec![Rename, Remove]]);
        }
        assert_eq!(
            commands(ConnectionStatus::Disconnected),
            [vec![SwitchTo], vec![SwitchTo, Rename, Remove]]
        );
    }

    #[test]
    fn why_a_host_is_lost_is_said_on_its_own_row_and_only_while_it_is() {
        let problem = AddressProblem::Certificate { host: LAB.into() };
        let problems = |status| {
            let rows = on_lab(status, Some(&problem));
            rows.into_iter().map(|row| row.problem).collect::<Vec<_>>()
        };
        assert_eq!(problems(ConnectionStatus::Ready), [None, None]);
        let lost = [None, Some(problem.clone())];
        assert_eq!(problems(ConnectionStatus::Disconnected), lost);
    }
}
