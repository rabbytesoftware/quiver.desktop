//! The four connection mutations and what each one means for the screen (port of
//! `use-connection-actions.ts`): the outcome to toast, and for a switch the list update the daemon never
//! announces itself.

use super::add_form::AddSubmission;
use super::outcome::ConnectionOutcome;
use crate::connection::{Backend, ConnectionStore};
use crate::domain::ConnectionStatus;
use crate::saved_settings::SavedSettings;

/// The health probe before pairing (`/v0/health`, tokenless). Any failure reads as unreachable.
pub async fn is_reachable(
    backend: &dyn Backend,
    url: &str,
) -> bool {
    backend.check_remote_health(url).await.is_ok()
}

/// `switch_connection` does not itself emit `connection://changed`: the list is unchanged by a switch,
/// only which entry is active, so that is updated here rather than waiting for an event that never
/// comes. The backend has already started the new connection, so `status()` is current when the switch
/// returns.
pub async fn connect(
    backend: &dyn Backend,
    connections: &ConnectionStore,
    id: &str,
    status: impl FnOnce() -> ConnectionStatus,
) -> ConnectionOutcome {
    if backend.switch_connection(id).await.is_err() {
        return ConnectionOutcome::ConnectFailed;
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
            ConnectionOutcome::AddFailed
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

fn forget_saved(
    saved: &SavedSettings,
    id: &str,
) {
    if let Err(err) = saved.forget_host(id) {
        log::error!("remote: what was saved for {id} could not be deleted: {err}");
    }
    let host = id.to_string();
    drop(saved.in_order(move |saved| saved.settle(&host)));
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
        return ConnectionOutcome::RemoveFailed;
    }
    if backend.remove_connection(id).await.is_err() {
        keep_saved(saved, id);
        return ConnectionOutcome::RemoveFailed;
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
        assert!(is_reachable(&backend, "http://h").await);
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
        assert_eq!(refused, ConnectionOutcome::RemoveFailed);
        let removed = remove(&backend, &saved, "a").await;
        assert_eq!(removed, ConnectionOutcome::Removed);
        assert_eq!(saved.of(LOCAL_CONNECTION_ID, "game@1"), before);
        assert!(!is_being_removed(&file, LOCAL_CONNECTION_ID));
        assert_eq!(saved.of("a", "game@1"), SavedArrow::default());
    }

    #[tokio::test]
    async fn a_connection_whose_removal_cannot_be_noted_stays() {
        let (backend, file) = (FakeBackend::new(), MemorySettingsFile::default());
        file.lock().insert("a".into(), "broken".into());
        let saved = SavedSettings::new(Arc::new(file), Arc::new(MemorySecrets::default()));
        let answer = remove(&backend, &saved, "a").await;
        assert_eq!(answer, ConnectionOutcome::RemoveFailed);
        assert_eq!(backend.calls(), Vec::<String>::new());
    }
}
