use std::sync::Arc;

use super::KeyValueStore;

const KEY: &str = "quiver:core-left-for-an-update";
const NOBODY: &str = "";

pub struct LeftCore {
    store: Arc<dyn KeyValueStore>,
}

impl LeftCore {
    pub fn new(store: Arc<dyn KeyValueStore>) -> Self {
        Self { store }
    }

    pub fn keep(
        &self,
        starter: &str,
    ) -> Result<(), String> {
        self.store.set(KEY, starter)
    }

    pub fn take(&self) -> Result<Option<String>, String> {
        let kept = self.store.get(KEY)?.filter(|starter| starter != NOBODY);
        if kept.is_some() {
            self.store.set(KEY, NOBODY)?;
        }
        Ok(kept)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::InMemoryKeyValueStore;

    #[test]
    fn the_starter_of_a_core_that_was_left_is_taken_once() {
        let store = Arc::new(InMemoryKeyValueStore::new());
        let left = LeftCore::new(store.clone());
        assert_eq!(left.take(), Ok(None));
        left.keep("one").unwrap();
        left.keep("two").unwrap();
        let next = LeftCore::new(store);
        assert_eq!(next.take(), Ok(Some("two".into())));
        assert_eq!(next.take(), Ok(None));
    }
}
