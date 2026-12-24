//! The four connection mutations and what each one means for the screen (port of
//! `use-connection-actions.ts`): the outcome to toast, and for a switch the list update the daemon never
//! announces itself.

use super::add_form::AddSubmission;
use super::address_problem::AddressProblem;
use super::outcome::ConnectionOutcome;
use crate::connection::{Backend, ConnectionStore};
use crate::domain::ConnectionStatus;

pub async fn check_address(
    backend: &dyn Backend,
    url: &str,
) -> std::result::Result<String, AddressProblem> {
    Ok(backend.check_remote_health(url).await?)
}

pub async fn connect(
    backend: &dyn Backend,
    connections: &ConnectionStore,
    id: &str,
    status: impl FnOnce() -> ConnectionStatus,
) -> ConnectionOutcome {
    if let Err(err) = backend.switch_connection(id).await {
        return ConnectionOutcome::refused_by(err, ConnectionOutcome::ConnectFailed);
    }
    let current = connections.snapshot();
    connections.set_from_event(current.connections, id);
    ConnectionOutcome::Connected { status: status() }
}

pub async fn add(
    backend: &dyn Backend,
    submission: &AddSubmission,
) -> ConnectionOutcome {
    match backend
        .add_connection(&submission.name, &submission.url, &submission.code)
        .await
    {
        Ok(_) => ConnectionOutcome::Added,
        Err(err) => {
            log::warn!("remote: adding {} failed: {err}", submission.url);
            ConnectionOutcome::refused_by(err, ConnectionOutcome::AddFailed)
        }
    }
}

pub async fn rename(
    backend: &dyn Backend,
    id: &str,
    name: &str,
) -> ConnectionOutcome {
    match backend.rename_connection(id, name).await {
        Ok(()) => ConnectionOutcome::Renamed,
        Err(_) => ConnectionOutcome::RenameFailed,
    }
}

pub async fn remove(
    backend: &dyn Backend,
    id: &str,
) -> ConnectionOutcome {
    match backend.remove_connection(id).await {
        Ok(()) => ConnectionOutcome::Removed,
        Err(_) => ConnectionOutcome::RemoveFailed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection::FakeBackend;
    use crate::domain::local_connection;

    #[tokio::test]
    async fn a_switch_marks_the_new_connection_active_and_reports_the_status_it_ended_in() {
        let backend = FakeBackend::new();
        let store = ConnectionStore::default();
        store.set_from_event(vec![local_connection()], "local");
        let outcome = connect(&backend, &store, "r1", || ConnectionStatus::Disconnected).await;
        assert_eq!(
            outcome,
            ConnectionOutcome::Connected {
                status: ConnectionStatus::Disconnected
            }
        );
        assert_eq!(store.snapshot().active_id, "r1");
        assert_eq!(backend.call_count("switch_connection r1"), 1);
    }

    #[tokio::test]
    async fn add_rename_and_remove_report_their_success_outcomes() {
        let backend = FakeBackend::new();
        let sub = AddSubmission {
            name: "Home".into(),
            url: "http://h".into(),
            code: "123456".into(),
        };
        assert_eq!(add(&backend, &sub).await, ConnectionOutcome::Added);
        assert_eq!(rename(&backend, "a", "B").await, ConnectionOutcome::Renamed);
        assert_eq!(remove(&backend, "a").await, ConnectionOutcome::Removed);
        assert_eq!(
            check_address(&backend, "http://h").await,
            Ok("http://h".into())
        );
        assert_eq!(backend.call_count("add_connection Home http://h 123456"), 1);
    }

    #[tokio::test]
    async fn a_bad_certificate_is_named_when_adding_and_when_switching() {
        let backend = FakeBackend::new();
        backend.refuse_the_certificate_of("h");
        let refused = ConnectionOutcome::CertificateRefused { host: "h".into() };
        let sub = AddSubmission {
            name: "Home".into(),
            url: "https://h".into(),
            code: "123456".into(),
        };
        let problem = AddressProblem::Certificate { host: "h".into() };
        assert_eq!(check_address(&backend, "https://h").await, Err(problem));
        assert_eq!(add(&backend, &sub).await, refused);
        let store = ConnectionStore::default();
        let switched = connect(&backend, &store, "r1", || ConnectionStatus::Ready).await;
        assert_eq!(switched, refused);
        assert_eq!(store.snapshot().active_id, "local");
    }
}
