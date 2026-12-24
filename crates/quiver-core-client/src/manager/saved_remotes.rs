use std::sync::{Arc, Mutex, PoisonError};

use crate::stores::SettingsStore;
use crate::types::ConnectionConfig;
use crate::{Error, Result};

const CONNECTIONS_STORE: &str = "connections.json";
const STORE_KEY: &str = "connections";

pub(super) struct SavedRemotes {
    settings: Arc<dyn SettingsStore>,
    changing: Mutex<()>,
}

impl SavedRemotes {
    pub(super) fn new(settings: Arc<dyn SettingsStore>) -> Self {
        Self {
            settings,
            changing: Mutex::default(),
        }
    }

    pub(super) fn all(&self) -> Vec<ConnectionConfig> {
        let Some(value) = self.settings.get(CONNECTIONS_STORE, STORE_KEY) else {
            return vec![];
        };
        serde_json::from_value(value).unwrap_or_default()
    }

    pub(super) fn find(
        &self,
        id: &str,
    ) -> Result<ConnectionConfig> {
        let _unchanged = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut saved = self.all().into_iter();
        saved
            .find(|remote| remote.id == id)
            .ok_or_else(|| Error::ConnectionNotFound(id.to_owned()))
    }

    pub(super) fn while_saved<T>(
        &self,
        id: &str,
        act: impl FnOnce() -> T,
    ) -> Result<T> {
        let _unchanged = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.all().iter().any(|remote| remote.id == id) {
            return Err(Error::ConnectionNotFound(id.to_owned()));
        }
        Ok(act())
    }

    pub(super) fn change(
        &self,
        change: impl FnOnce(&mut Vec<ConnectionConfig>) -> Result<()>,
    ) -> Result<()> {
        let _alone = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut remotes = self.all();
        change(&mut remotes)?;
        let value = serde_json::to_value(remotes).map_err(|e| Error::Settings(e.to_string()))?;
        self.settings.set(CONNECTIONS_STORE, STORE_KEY, value)
    }

    pub(super) fn move_to(
        &self,
        id: &str,
        address: &str,
    ) -> Result<()> {
        self.change(|remotes| {
            for remote in remotes.iter_mut().filter(|remote| remote.id == id) {
                remote.url = Some(address.to_owned());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;
    use crate::local::default_config;
    use crate::stores::MemorySettingsStore;

    const CHANGES: usize = 32;

    #[test]
    fn changes_made_at_the_same_time_are_all_kept() {
        let remotes = SavedRemotes::new(Arc::new(MemorySettingsStore::new()));
        let add_one = || {
            remotes.change(|remotes| {
                remotes.push(default_config());
                Ok(())
            })
        };
        thread::scope(|scope| {
            for _ in 0..CHANGES {
                scope.spawn(|| add_one().unwrap());
            }
        });
        assert_eq!(remotes.all(), vec![default_config(); CHANGES]);
    }

    #[test]
    fn only_the_remote_that_moved_gets_the_new_address() {
        let remotes = SavedRemotes::new(Arc::new(MemorySettingsStore::new()));
        let named = |id: &str, url: &str| ConnectionConfig {
            id: id.into(),
            url: Some(url.into()),
            ..default_config()
        };
        let saved = vec![named("a", "http://a"), named("b", "http://b")];
        remotes
            .change(|remotes| {
                *remotes = saved;
                Ok(())
            })
            .unwrap();
        remotes.move_to("b", "https://b").unwrap();
        remotes.move_to("gone", "https://gone").unwrap();
        let wanted = vec![named("a", "http://a"), named("b", "https://b")];
        assert_eq!(remotes.all(), wanted);
        assert_eq!(remotes.find("b").unwrap(), wanted[1]);
        let gone = remotes.find("gone").unwrap_err().to_string();
        assert_eq!(gone, "connection gone not found");
        assert_eq!(remotes.while_saved("b", || "done").unwrap(), "done");
        let refused = remotes.while_saved("gone", || panic!("nothing is saved under it"));
        assert_eq!(refused.unwrap_err().to_string(), gone);
    }
}
