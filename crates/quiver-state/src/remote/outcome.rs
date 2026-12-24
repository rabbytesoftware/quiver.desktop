use super::address_problem::AddressProblem;
use crate::domain::ConnectionStatus;
use crate::i18n::{en::remote, Key, Params, Translator};
use crate::Error;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConnectionOutcome {
    Connected { status: ConnectionStatus },
    Superseded,
    HostRemoved,
    ConnectFailed,
    Refused(AddressProblem),
    Added,
    AddFailed,
    Renamed,
    RenameFailed,
    Removed,
    RemoveFailed,
}

fn toast_key(outcome: &ConnectionOutcome) -> Option<Key> {
    let key = match outcome {
        ConnectionOutcome::Superseded | ConnectionOutcome::HostRemoved => return None,
        ConnectionOutcome::Connected {
            status: ConnectionStatus::Disconnected,
        } => remote::TOAST_DISCONNECTED,
        ConnectionOutcome::Connected { .. } => return None,
        ConnectionOutcome::ConnectFailed => remote::TOAST_CONNECT_FAILED,
        ConnectionOutcome::Refused(problem) => problem.key(),
        ConnectionOutcome::Added => remote::TOAST_ADDED,
        ConnectionOutcome::AddFailed => remote::TOAST_ADD_FAILED,
        ConnectionOutcome::Renamed => remote::TOAST_RENAMED,
        ConnectionOutcome::RenameFailed => remote::TOAST_RENAME_FAILED,
        ConnectionOutcome::Removed => remote::TOAST_REMOVED,
        ConnectionOutcome::RemoveFailed => remote::TOAST_REMOVE_FAILED,
    };
    Some(key)
}

pub fn toast_for(
    tr: &Translator,
    outcome: &ConnectionOutcome,
    name: &str,
) -> Option<String> {
    if let ConnectionOutcome::Refused(problem) = outcome {
        return Some(problem.text(tr));
    }
    let key = toast_key(outcome)?;
    Some(tr.t_with(key, &Params::new().with("name", name)))
}

impl ConnectionOutcome {
    pub(super) fn refused_by(
        error: Error,
        otherwise: Self,
    ) -> Self {
        match error {
            Error::Superseded => return Self::Superseded,
            Error::HostRemoved => return Self::HostRemoved,
            _ => {}
        }
        match AddressProblem::from(error) {
            AddressProblem::Unreachable => otherwise,
            problem => Self::Refused(problem),
        }
    }

    pub fn has_failed(&self) -> bool {
        match self {
            Self::Connected { status } => *status == ConnectionStatus::Disconnected,
            Self::Superseded | Self::HostRemoved | Self::Added | Self::Renamed | Self::Removed => {
                false
            }
            Self::ConnectFailed
            | Self::Refused(_)
            | Self::AddFailed
            | Self::RenameFailed
            | Self::RemoveFailed => true,
        }
    }

    pub fn closes_dialog(&self) -> bool {
        matches!(self, Self::Added | Self::Renamed | Self::Removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_switch_that_did_not_end_well_says_something() {
        let tr = Translator::default();
        let up = ConnectionOutcome::Connected {
            status: ConnectionStatus::Ready,
        };
        let down = ConnectionOutcome::Connected {
            status: ConnectionStatus::Disconnected,
        };
        for silent in [
            up,
            ConnectionOutcome::Superseded,
            ConnectionOutcome::HostRemoved,
        ] {
            assert_eq!(toast_for(&tr, &silent, "Home"), None, "{silent:?}");
            assert!(!silent.has_failed());
        }
        let said = |outcome| toast_for(&tr, outcome, "Home").unwrap();
        assert_eq!(said(&down), "Couldn't reach Home");
        assert_eq!(
            said(&ConnectionOutcome::ConnectFailed),
            "Couldn't switch to Home"
        );
        let refused = ConnectionOutcome::Refused(AddressProblem::Certificate { host: "h".into() });
        assert_eq!(said(&refused), "The certificate of h isn't valid");
    }

    #[test]
    fn every_outcome_has_its_own_message_and_only_successes_close_a_dialog() {
        let tr = Translator::default();
        let all = [
            ConnectionOutcome::Added,
            ConnectionOutcome::AddFailed,
            ConnectionOutcome::Renamed,
            ConnectionOutcome::RenameFailed,
            ConnectionOutcome::Removed,
            ConnectionOutcome::RemoveFailed,
        ];
        let messages: Vec<_> = all
            .iter()
            .filter_map(|outcome| toast_for(&tr, outcome, "X"))
            .collect();
        let mut unique = messages.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), all.len());
        assert!(messages.iter().all(|m| m.contains('X')));
        let closes: Vec<_> = all.iter().map(|o| o.closes_dialog()).collect();
        assert_eq!(closes, [true, false, true, false, true, false]);
    }
}
