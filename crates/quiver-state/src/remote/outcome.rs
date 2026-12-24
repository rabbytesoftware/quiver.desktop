use super::address_problem::certificate_text;
use crate::domain::ConnectionStatus;
use crate::i18n::{en::remote, Key, Params, Translator};
use crate::Error;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConnectionOutcome {
    Connected { status: ConnectionStatus },
    ConnectFailed,
    CertificateRefused { host: String },
    Added,
    AddFailed,
    Renamed,
    RenameFailed,
    Removed,
    RemoveFailed,
}

pub fn toast_key(outcome: &ConnectionOutcome) -> Key {
    match outcome {
        ConnectionOutcome::Connected {
            status: ConnectionStatus::Disconnected,
        } => remote::TOAST_DISCONNECTED,
        ConnectionOutcome::Connected { .. } => remote::TOAST_CONNECTED,
        ConnectionOutcome::ConnectFailed => remote::TOAST_CONNECT_FAILED,
        ConnectionOutcome::CertificateRefused { .. } => remote::CERTIFICATE_INVALID,
        ConnectionOutcome::Added => remote::TOAST_ADDED,
        ConnectionOutcome::AddFailed => remote::TOAST_ADD_FAILED,
        ConnectionOutcome::Renamed => remote::TOAST_RENAMED,
        ConnectionOutcome::RenameFailed => remote::TOAST_RENAME_FAILED,
        ConnectionOutcome::Removed => remote::TOAST_REMOVED,
        ConnectionOutcome::RemoveFailed => remote::TOAST_REMOVE_FAILED,
    }
}

pub fn toast_for(
    tr: &Translator,
    outcome: &ConnectionOutcome,
    name: &str,
) -> String {
    if let ConnectionOutcome::CertificateRefused { host } = outcome {
        return certificate_text(tr, host);
    }
    tr.t_with(toast_key(outcome), &Params::new().with("name", name))
}

impl ConnectionOutcome {
    pub(super) fn refused_by(
        error: Error,
        otherwise: Self,
    ) -> Self {
        match error {
            Error::Certificate { host } => Self::CertificateRefused { host },
            _ => otherwise,
        }
    }

    pub fn has_failed(&self) -> bool {
        match self {
            Self::Connected { status } => *status == ConnectionStatus::Disconnected,
            Self::Added | Self::Renamed | Self::Removed => false,
            Self::ConnectFailed
            | Self::CertificateRefused { .. }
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
    fn a_switch_toasts_what_the_status_became() {
        let tr = Translator::default();
        let up = ConnectionOutcome::Connected {
            status: ConnectionStatus::Ready,
        };
        let down = ConnectionOutcome::Connected {
            status: ConnectionStatus::Disconnected,
        };
        assert_eq!(toast_for(&tr, &up, "Home"), "Connected to Home");
        assert_eq!(toast_for(&tr, &down, "Home"), "Couldn't reach Home");
        assert_eq!(
            toast_for(&tr, &ConnectionOutcome::ConnectFailed, "Home"),
            "Couldn't switch to Home"
        );
        let refused = ConnectionOutcome::CertificateRefused { host: "h".into() };
        assert_eq!(
            toast_for(&tr, &refused, "Home"),
            "The certificate of h isn't valid"
        );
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
        let messages: Vec<_> = all.iter().map(|o| toast_for(&tr, o, "X")).collect();
        let mut unique = messages.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), messages.len());
        assert!(messages.iter().all(|m| m.contains('X')));
        let closes: Vec<_> = all.iter().map(|o| o.closes_dialog()).collect();
        assert_eq!(closes, [true, false, true, false, true, false]);
    }
}
