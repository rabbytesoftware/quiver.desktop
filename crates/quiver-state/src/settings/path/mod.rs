mod path_state;
mod path_status;
mod path_store;

pub use path_state::PathState;
pub use path_status::PathStatus;
pub use path_store::PathStore;

pub fn path_state(status: &PathStatus) -> PathState {
    match (status.on_path, status.configured) {
        (true, _) => PathState::Ready,
        (false, true) => PathState::Restart,
        (false, false) => PathState::Setup,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::invoke::ActionFailure;

    fn status(
        on_path: bool,
        configured: bool,
    ) -> PathStatus {
        PathStatus {
            bin_dir: "/b".into(),
            on_path,
            configured,
            files: vec![],
        }
    }

    fn fail(code: Option<u16>) -> ActionFailure {
        ActionFailure {
            status: code,
            message: "boom".into(),
        }
    }

    #[test]
    fn the_state_follows_what_the_daemon_sees() {
        assert_eq!(path_state(&status(true, true)), PathState::Ready);
        assert_eq!(path_state(&status(true, false)), PathState::Ready);
        assert_eq!(path_state(&status(false, true)), PathState::Restart);
        assert_eq!(path_state(&status(false, false)), PathState::Setup);
    }

    #[test]
    fn loading_stores_the_status() {
        let mut store = PathStore::default();
        assert!(store.loading);
        store.begin_load();
        store.loaded(Ok(status(false, false)));
        assert!(!store.loading);
        assert!(store.status.is_some());
    }

    #[test]
    fn a_404_hides_the_row_any_other_failure_offers_a_retry() {
        let mut store = PathStore::default();
        store.loaded(Err(fail(Some(404))));
        assert!(store.unavailable && store.error.is_none());
        store.begin_load();
        assert!(!store.unavailable);
        store.loaded(Err(fail(Some(500))));
        assert_eq!(store.error.as_deref(), Some("boom"));
        assert!(!store.unavailable);
    }

    #[test]
    fn setup_failure_is_inline_and_keeps_the_status() {
        let mut store = PathStore::default();
        store.loaded(Ok(status(false, false)));
        store.begin_setup();
        assert!(store.setting_up);
        store.setup_done(Err(fail(None)));
        assert!(!store.setting_up);
        assert_eq!(store.setup_error.as_deref(), Some("boom"));
        assert!(store.status.is_some());
        store.begin_setup();
        assert!(store.setup_error.is_none());
        store.setup_done(Ok(status(false, true)));
        assert_eq!(
            path_state(store.status.as_ref().unwrap()),
            PathState::Restart
        );
    }
}
