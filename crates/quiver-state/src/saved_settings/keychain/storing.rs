use std::sync::MutexGuard;

use super::{refused, SecretName};
use crate::saved_settings::unsaved_values::UnsavedValues;
use crate::saved_settings::writing::Writing;
use crate::saved_settings::{hold, SaveOutcome, SavedHost, SavedSettings, Saving, NOTHING};
use crate::Error;

impl SavedSettings {
    pub(super) fn begin(
        &self,
        writing: &mut MutexGuard<'_, Writing>,
        name: &SecretName,
        value: &str,
        note: impl FnOnce(&mut SavedHost),
    ) -> crate::Result<SecretName> {
        let account = name.new_account();
        self.change_if_listed(writing, &name.host, |saved, unsaved| {
            note(saved);
            saved.to_delete.insert(account.clone());
            unsaved.begin(name, value, &account);
        })?;
        writing.accounts_in_use.insert(account.clone());
        Ok(account)
    }

    pub(super) fn try_keep_in(
        &self,
        account: &SecretName,
        value: &str,
    ) -> bool {
        let kept = self.secrets.set(account, value);
        if let Err(message) = &kept {
            log::warn!("saved settings: {}", refused(account, message.clone()));
        }
        kept.is_ok()
    }

    pub(super) fn end(
        &self,
        account: &SecretName,
        change: impl FnOnce(&mut SavedHost, &mut UnsavedValues, &SecretName),
        if_the_file_fails: impl FnOnce(&mut UnsavedValues, &SecretName),
    ) -> crate::Result<()> {
        let mut writing = hold(&self.writing);
        writing.accounts_in_use.remove(account);
        let ended = self.change_if_listed(&writing, &account.host, |saved, unsaved| {
            let Some(name) = unsaved.written_to(account) else {
                return;
            };
            change(saved, unsaved, &name);
        });
        let left = self.unsaved.read(|unsaved| unsaved.written_to(account));
        if let Some(name) = left {
            self.unsaved
                .update(|unsaved| if_the_file_fails(unsaved, &name));
        }
        drop(self.clean_up(&account.host));
        ended
    }

    fn write(
        &self,
        account: &SecretName,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        let is_kept = self.try_keep_in(account, value);
        let mut outcome = SaveOutcome::Overtaken;
        let change = |saved: &mut SavedHost, unsaved: &mut UnsavedValues, name: &SecretName| {
            if is_kept {
                unsaved.remove(name);
                saved.record_written(name, account);
                saved.take_mark_off(name);
                outcome = SaveOutcome::Saved;
                return;
            }
            unsaved.refuse(name);
            saved.put(name, NOTHING);
            saved.mark_not_saved(name);
            outcome = SaveOutcome::ForNextRun;
        };
        self.end(account, change, UnsavedValues::refuse)?;
        Ok(outcome)
    }

    fn begin_saving(
        &self,
        saving: &Saving,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<SecretName> {
        let mut writing = hold(&self.writing);
        saving.check(&writing)?;
        self.begin(&mut writing, name, value, |saved| {
            saved.mark_not_saved(name);
        })
    }

    pub(in crate::saved_settings) async fn store_secret(
        &self,
        saving: &Saving,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        let account = self.begin_saving(saving, name, value)?;
        let (saved, value) = (self.clone(), value.to_string());
        tokio::task::spawn_blocking(move || saved.write(&account, &value))
            .await
            .map_err(|err| Error::Backend(err.to_string()))?
    }
}
