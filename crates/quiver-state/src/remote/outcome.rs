use super::address_problem::AddressProblem;
use crate::domain::ConnectionStatus;
use crate::i18n::en::{remote, sidebar};
use crate::i18n::{Key, Params, Translator};
use crate::refused::{sentence, RefusedPress};
use crate::Error;

#[derive(Clone, PartialEq, Debug)]
pub enum ConnectionOutcome {
    Connected { status: ConnectionStatus },
    Superseded,
    HostRemoved,
    ConnectFailed(Error),
    Added,
    AddFailed(Error),
    Renamed,
    RenameFailed(Error),
    Removed,
    RemoveFailed(Error),
}

fn named(
    key: Key,
    name: &str,
    tr: &Translator,
) -> String {
    tr.t_with(key, &Params::new().with("name", name))
}

pub fn toast_for(
    tr: &Translator,
    outcome: &ConnectionOutcome,
    name: &str,
) -> Option<String> {
    let key = match outcome {
        ConnectionOutcome::Added => remote::TOAST_ADDED,
        ConnectionOutcome::Renamed => remote::TOAST_RENAMED,
        ConnectionOutcome::Removed => remote::TOAST_REMOVED,
        _ => return None,
    };
    Some(named(key, name, tr))
}

impl ConnectionOutcome {
    pub(super) fn refused_by(
        error: Error,
        otherwise: impl FnOnce(Error) -> Self,
    ) -> Self {
        match error {
            Error::Superseded => Self::Superseded,
            Error::HostRemoved => Self::HostRemoved,
            refused => otherwise(refused),
        }
    }

    pub fn refusal(
        &self,
        name: &str,
        problem: Option<&AddressProblem>,
        tr: &Translator,
    ) -> Option<RefusedPress> {
        let (key, error) = match self {
            Self::Connected {
                status: ConnectionStatus::Disconnected,
            } => {
                let title = named(remote::TOAST_DISCONNECTED, name, tr);
                let unreachable = || tr.t(sidebar::UNREACHABLE);
                let reason = problem.map_or_else(unreachable, |problem| problem.text(tr));
                return Some(RefusedPress::saying(title, sentence(&reason)));
            }
            Self::ConnectFailed(error) => (remote::TOAST_CONNECT_FAILED, error),
            Self::AddFailed(error) => (remote::TOAST_ADD_FAILED, error),
            Self::RenameFailed(error) => (remote::TOAST_RENAME_FAILED, error),
            Self::RemoveFailed(error) => (remote::TOAST_REMOVE_FAILED, error),
            Self::Connected { .. }
            | Self::Superseded
            | Self::HostRemoved
            | Self::Added
            | Self::Renamed
            | Self::Removed => return None,
        };
        Some(RefusedPress::of(named(key, name, tr), error, tr))
    }

    pub fn closes_dialog(&self) -> bool {
        matches!(self, Self::Added | Self::Renamed | Self::Removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_outcome_says_what_it_is_and_why() {
        use ConnectionOutcome as O;
        let certificate = || AddressProblem::Certificate { host: "h".into() };
        let connected = |status| O::Connected { status };
        let refused = || Error::Certificate { host: "h".into() };
        let away = || Error::Unreachable("tcp 10.0.0.1:7420".into());
        let bad = "The certificate of h isn't valid.";
        let lost = "Can't reach quiver.core.";
        for (outcome, problem, toast, refusal) in [
            (connected(ConnectionStatus::Ready), None, None, None),
            (O::Superseded, None, None, None),
            (O::HostRemoved, None, None, None),
            (O::Added, None, Some("Added Home"), None),
            (O::Renamed, None, Some("Renamed to Home"), None),
            (O::Removed, None, Some("Removed Home"), None),
            (
                connected(ConnectionStatus::Disconnected),
                None,
                None,
                Some(("Couldn't reach Home", lost)),
            ),
            (
                connected(ConnectionStatus::Disconnected),
                Some(certificate()),
                None,
                Some(("Couldn't reach Home", bad)),
            ),
            (
                O::ConnectFailed(refused()),
                None,
                None,
                Some(("Couldn't switch to Home", bad)),
            ),
            (
                O::AddFailed(away()),
                None,
                None,
                Some(("Couldn't add Home", lost)),
            ),
            (
                O::RenameFailed(away()),
                None,
                None,
                Some(("Couldn't rename to Home", lost)),
            ),
            (
                O::RemoveFailed(away()),
                None,
                None,
                Some(("Couldn't remove Home", lost)),
            ),
        ] {
            let tr = Translator::default();
            let said = toast_for(&tr, &outcome, "Home");
            assert_eq!(said.as_deref(), toast, "{outcome:?}");
            let wanted = refusal
                .map(|(title, reason)| RefusedPress::saying(title.to_owned(), reason.to_owned()));
            let told = outcome.refusal("Home", problem.as_ref(), &tr);
            assert_eq!(told, wanted, "{outcome:?}");
            assert_eq!(outcome.closes_dialog(), toast.is_some(), "{outcome:?}");
        }
    }
}
