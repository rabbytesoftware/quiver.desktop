use super::add_form::AddSubmission;
use super::address_problem::AddressProblem;
use super::outcome::ConnectionOutcome;
use crate::connection::{Backend, ConnectionStore};
use crate::domain::ConnectionStatus;
use crate::saved_settings::SavedSettings;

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
            log::warn!("remote: a host could not be added: {err}");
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
        Err(err) => ConnectionOutcome::RenameFailed(err),
    }
}

fn forget_saved(
    saved: &SavedSettings,
    id: &str,
) {
    if let Err(err) = saved.forget_host(id) {
        log::error!("remote: what was saved for {id} could not be deleted: {err}");
    }
    drop(saved.clean_up(id));
}

fn keep_saved(
    saved: &SavedSettings,
    id: &str,
) {
    if let Err(err) = saved.cancel_removal(id) {
        log::error!("remote: the removal of {id} is still noted: {err}");
    }
}

pub async fn remove(
    backend: &dyn Backend,
    saved: &SavedSettings,
    id: &str,
) -> ConnectionOutcome {
    if let Err(err) = saved.begin_removal(id) {
        log::error!("remote: {id} stays, its removal could not be noted: {err}");
        return ConnectionOutcome::RemoveFailed(err);
    }
    if let Err(err) = backend.remove_connection(id).await {
        keep_saved(saved, id);
        return ConnectionOutcome::RemoveFailed(err);
    }
    forget_saved(saved, id);
    ConnectionOutcome::Removed
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::connection::FakeBackend;
    use crate::domain::{local_connection, ConsentPermission, LOCAL_CONNECTION_ID};
    use crate::saved_settings::{
        in_memory_settings, MemorySecrets, MemorySettingsFile, SavedArrow,
    };
    use crate::Error;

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
        assert_eq!(
            remove(&backend, &in_memory_settings(), "a").await,
            ConnectionOutcome::Removed
        );
        assert_eq!(
            check_address(&backend, "http://h").await,
            Ok("http://h".into())
        );
        assert_eq!(backend.call_count("add_connection Home http://h 123456"), 1);
    }

    fn is_being_removed(
        file: &MemorySettingsFile,
        host: &str,
    ) -> bool {
        file.lock()[host]["being_removed"] == true
    }

    #[tokio::test]
    async fn only_a_connection_that_was_removed_loses_what_was_saved_for_it() {
        let (backend, file) = (FakeBackend::new(), MemorySettingsFile::default());
        let saved = SavedSettings::new(Arc::new(file.clone()), Arc::new(MemorySecrets::default()));
        let answer = [ConsentPermission::default()];
        for host in [LOCAL_CONNECTION_ID, "a"] {
            saved.allow(host, "game@1", "_execute", &answer).unwrap();
        }
        let before = saved.of(LOCAL_CONNECTION_ID, "game@1");
        let refused = remove(&backend, &saved, LOCAL_CONNECTION_ID).await;
        assert!(matches!(refused, ConnectionOutcome::RemoveFailed(_)));
        let removed = remove(&backend, &saved, "a").await;
        assert_eq!(removed, ConnectionOutcome::Removed);
        assert_eq!(saved.of(LOCAL_CONNECTION_ID, "game@1"), before);
        assert!(!is_being_removed(&file, LOCAL_CONNECTION_ID));
        assert_eq!(saved.of("a", "game@1"), SavedArrow::default());
    }

    #[tokio::test]
    async fn a_connection_whose_removal_cannot_be_noted_stays() {
        let (backend, file) = (FakeBackend::new(), MemorySettingsFile::default());
        let saved = SavedSettings::new(Arc::new(file.clone()), Arc::new(MemorySecrets::default()));
        file.lock().insert("a".into(), "broken".into());
        let answer = remove(&backend, &saved, "a").await;
        assert!(matches!(answer, ConnectionOutcome::RemoveFailed(_)));
        assert_eq!(backend.calls(), Vec::<String>::new());
    }

    #[tokio::test]
    async fn a_bad_certificate_is_named_when_adding_and_when_switching() {
        let backend = FakeBackend::new();
        backend.refuse_the_certificate_of("h");
        let sub = AddSubmission {
            name: "Home".into(),
            url: "https://h".into(),
            code: "123456".into(),
        };
        let problem = AddressProblem::Certificate { host: "h".into() };
        let refused = || Error::Certificate { host: "h".into() };
        assert_eq!(check_address(&backend, "https://h").await, Err(problem));
        assert_eq!(
            add(&backend, &sub).await,
            ConnectionOutcome::AddFailed(refused())
        );
        let store = ConnectionStore::default();
        let switched = connect(&backend, &store, "r1", || ConnectionStatus::Ready).await;
        assert_eq!(switched, ConnectionOutcome::ConnectFailed(refused()));
        assert_eq!(store.snapshot().active_id, "local");
    }

    #[tokio::test]
    async fn a_switch_that_was_overtaken_or_whose_host_is_gone_changes_nothing() {
        let backend = FakeBackend::new();
        let store = ConnectionStore::default();
        for (answer, expected) in [
            (Error::Superseded, ConnectionOutcome::Superseded),
            (Error::HostRemoved, ConnectionOutcome::HostRemoved),
        ] {
            let error = std::sync::Mutex::new(Some(answer));
            backend.answer_switches_with(move |_| {
                let error = error.lock().unwrap().take();
                async move { Err(error.unwrap()) }
            });
            let outcome = connect(&backend, &store, "r1", || ConnectionStatus::Ready).await;
            assert_eq!(outcome, expected);
            assert_eq!(store.snapshot().active_id, LOCAL_CONNECTION_ID);
        }
    }
}
