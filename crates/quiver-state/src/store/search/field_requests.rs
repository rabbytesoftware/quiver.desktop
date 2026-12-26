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
}

#[cfg(test)]
mod tests {
    use super::super::SearchState;
    use super::*;

    fn with_a_request() -> SearchStore {
        let store = SearchStore::default();
        store.set_query("words");
        store.request_submit("submit");
        store
    }

    #[test]
    fn a_request_waits_until_it_is_taken() {
        let store = with_a_request();
        assert_eq!(store.snapshot().submit_query.as_deref(), Some("submit"));
        store.clear_submit();
        assert_eq!(store.snapshot().submit_query, None);
    }

    #[test]
    fn leaving_the_results_keeps_the_request_and_a_reset_drops_it() {
        let store = with_a_request();
        store.clear();
        assert_eq!(
            store.snapshot(),
            SearchState {
                submit_query: Some("submit".into()),
                ..SearchState::default()
            }
        );
        store.reset();
        assert_eq!(store.snapshot(), SearchState::default());
    }
}
