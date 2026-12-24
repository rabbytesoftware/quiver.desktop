use super::SearchStore;

impl SearchStore {
    pub fn request_submit(
        &self,
        query: &str,
    ) {
        self.store
            .update(|s| s.submit_query = Some(query.to_string()));
    }

    pub fn clear_submit(&self) {
        self.store.update(|s| s.submit_query = None);
    }

    pub fn request_restore(
        &self,
        query: &str,
    ) {
        self.store
            .update(|s| s.restore_query = Some(query.to_string()));
    }

    pub fn clear_restore(&self) {
        self.store.update(|s| s.restore_query = None);
    }
}

#[cfg(test)]
mod tests {
    use super::super::SearchState;
    use super::*;

    fn asked(store: &SearchStore) -> (Option<String>, Option<String>) {
        store
            .store()
            .read(|state| (state.submit_query.clone(), state.restore_query.clone()))
    }

    fn with_requests() -> SearchStore {
        let store = SearchStore::default();
        store.set_query("words");
        store.request_submit("submit");
        store.request_restore("restore");
        store
    }

    #[test]
    fn a_request_waits_until_it_is_taken() {
        let store = with_requests();
        assert_eq!(
            asked(&store),
            (Some("submit".into()), Some("restore".into()))
        );
        store.clear_submit();
        assert_eq!(asked(&store), (None, Some("restore".into())));
        store.clear_restore();
        assert_eq!(asked(&store), (None, None));
    }

    #[test]
    fn leaving_the_results_keeps_the_requests_and_a_reset_drops_them() {
        let store = with_requests();
        store.clear();
        assert_eq!(
            store.snapshot(),
            SearchState {
                submit_query: Some("submit".into()),
                restore_query: Some("restore".into()),
                ..SearchState::default()
            }
        );
        store.reset();
        assert_eq!(store.snapshot(), SearchState::default());
    }
}
