use tokio::task::JoinHandle;

use super::SecretName;
use crate::saved_settings::unsaved_values::UnsavedValues;
use crate::saved_settings::{hold, SavedSettings};
use crate::Error;

impl SavedSettings {
    fn begin_protecting(
        &self,
        name: &SecretName,
    ) -> crate::Result<Option<(SecretName, String)>> {
        let mut writing = hold(&self.writing);
        if self.is_in_memory(name) {
            return Ok(None);
        }
        let arrow = self.read_host(&name.host)?.arrows.remove(&name.arrow);
        let in_file = arrow.and_then(|mut arrow| arrow.values.remove(&name.variable));
        let Some(value) = in_file else {
            return Ok(None);
        };
        let account = self.begin(&mut writing, name, &value, |_| ())?;
        Ok(Some((account, value)))
    }

    fn move_to_the_keychain(
        &self,
        account: &SecretName,
        value: &str,
    ) -> crate::Result<()> {
        let is_kept = self.try_keep_in(account, value);
        self.end(
            account,
            |saved, unsaved, name| {
                unsaved.remove(name);
                if is_kept {
                    saved.record_written(name, account);
                }
            },
            UnsavedValues::remove,
        )
    }

    async fn move_in_background(
        self,
        account: SecretName,
        value: String,
    ) -> crate::Result<()> {
        tokio::task::spawn_blocking(move || self.move_to_the_keychain(&account, &value))
            .await
            .map_err(|err| Error::Backend(err.to_string()))?
    }

    pub(in crate::saved_settings) fn protect(
        &self,
        name: &SecretName,
    ) -> crate::Result<Option<JoinHandle<crate::Result<()>>>> {
        let Some((account, value)) = self.begin_protecting(name)? else {
            return Ok(None);
        };
        let saved = self.clone();
        Ok(Some(tokio::spawn(async move {
            let moved = saved.move_in_background(account, value).await;
            if let Err(err) = &moved {
                log::error!("saved settings: a value is still in the file: {err}");
            }
            moved
        })))
    }
}
