use tokio::task::JoinHandle;

use super::SecretName;
use crate::saved_settings::unsaved_values::UnsavedValues;
use crate::saved_settings::{hold, SavedSettings};

impl SavedSettings {
    fn begin_protecting(
        &self,
        name: &SecretName,
    ) -> crate::Result<Option<(SecretName, String)>> {
        let mut writing = hold(&self.writing);
        if self.unsaved.read(|unsaved| unsaved.get(name).is_some()) {
            return Ok(None);
        }
        let arrow = self.read_host(&name.host)?.arrows.remove(&name.arrow);
        let in_file = arrow.and_then(|mut arrow| arrow.values.remove(&name.variable));
        let Some(value) = in_file else {
            return Ok(None);
        };
        let account = self.begin(&mut writing, name, &value)?;
        Ok(Some((account, value)))
    }

    fn move_to_the_keychain(
        &self,
        account: &SecretName,
        value: &str,
    ) -> crate::Result<()> {
        let is_kept = self.is_kept_in(account, value);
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

    pub(in crate::saved_settings) fn protect(
        &self,
        name: &SecretName,
    ) -> crate::Result<Option<JoinHandle<crate::Result<()>>>> {
        let Some((account, value)) = self.begin_protecting(name)? else {
            return Ok(None);
        };
        let saved = self.clone();
        let moving =
            tokio::task::spawn_blocking(move || saved.move_to_the_keychain(&account, &value));
        Ok(Some(moving))
    }
}
