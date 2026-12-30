use std::sync::Arc;

use quiver_platform::placement::SavedWindow;
use quiver_state::persistence::KeyValueStore;

const MAIN: &str = "quiver-window";

#[derive(Clone)]
pub struct WindowMemory {
    store: Arc<dyn KeyValueStore>,
    key: String,
}

impl WindowMemory {
    pub fn of_main(store: Arc<dyn KeyValueStore>) -> Self {
        Self {
            store,
            key: MAIN.to_owned(),
        }
    }

    pub fn of_arrow(
        store: Arc<dyn KeyValueStore>,
        arrow: &str,
    ) -> Self {
        Self {
            store,
            key: format!("{MAIN}:{arrow}"),
        }
    }

    pub(in super::super) fn read(&self) -> Option<SavedWindow> {
        let saved = self.store.get(&self.key).ok().flatten()?;
        serde_json::from_str(&saved).ok()
    }

    pub(in super::super) fn write(
        &self,
        saved: &SavedWindow,
    ) {
        let written = serde_json::to_string(saved)
            .map_err(|error| error.to_string())
            .and_then(|value| self.store.set(&self.key, &value));
        if let Err(error) = written {
            log::warn!("could not save where the window is: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use quiver_platform::placement::Frame;
    use quiver_state::persistence::InMemoryKeyValueStore;

    use super::*;

    #[test]
    fn what_was_written_is_read_back_and_each_window_has_its_own() {
        let store = Arc::new(InMemoryKeyValueStore::default());
        let memory = WindowMemory::of_arrow(store.clone(), "github.com/id/doom");
        assert_eq!(memory.read(), None);
        let saved = SavedWindow {
            screen: "desk".to_owned(),
            frame: Frame {
                x: 12.0,
                y: 34.0,
                width: 900.0,
                height: 700.0,
            },
            maximized: true,
        };
        memory.write(&saved);
        assert_eq!(memory.read(), Some(saved));
        assert_eq!(WindowMemory::of_main(store).read(), None);
    }

    #[test]
    fn a_value_nobody_can_read_is_no_place() {
        let store = Arc::new(InMemoryKeyValueStore::default());
        store.set(MAIN, "{\"screen\":1}").unwrap();
        assert_eq!(WindowMemory::of_main(store).read(), None);
    }
}
