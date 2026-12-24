use super::{refused, SecretName};
use crate::saved_settings::unsaved_values::UnsavedValues;
use crate::saved_settings::{hold, SaveOutcome, SavedHost, SavedSettings, NOTHING};
use crate::Error;

impl SavedSettings {
    fn begin(
        &self,
        name: &SecretName,
        choose: impl FnOnce(&SavedHost, &UnsavedValues) -> Option<String>,
    ) -> crate::Result<Option<(SecretName, String)>> {
        let mut writing = hold(&self.writing);
        let mut begun = None;
        self.change_if_listed(&writing, &name.host, |saved, unsaved| {
            let Some(value) = choose(saved, unsaved) else {
                return;
            };
            let account = name.new_account();
            saved.to_delete.insert(account.clone());
            unsaved.begin(name, &value, &account);
            begun = Some((account, value));
        })?;
        let account = begun.as_ref().map(|(account, _)| account.clone());
        writing.accounts_in_use.extend(account);
        Ok(begun)
    }

    fn end(
        &self,
        account: &SecretName,
        was_written: bool,
    ) -> crate::Result<SaveOutcome> {
        let mut writing = hold(&self.writing);
        writing.accounts_in_use.remove(account);
        let mut outcome = SaveOutcome::Saved;
        let ended = self.change_if_listed(&writing, &account.host, |saved, unsaved| {
            let Some(name) = unsaved.written_to(account) else {
                return;
            };
            if was_written {
                unsaved.remove(&name);
                saved.record_written(&name, account);
                return;
            }
            unsaved.refuse(&name);
            saved.put(&name, NOTHING);
            outcome = SaveOutcome::ForNextRun;
        });
        if ended.is_err() {
            self.refuse_unrecorded(account);
        }
        ended.map(|()| outcome)
    }

    fn refuse_unrecorded(
        &self,
        account: &SecretName,
    ) {
        self.unsaved.update(|unsaved| {
            let Some(name) = unsaved.written_to(account) else {
                return;
            };
            unsaved.refuse(&name);
        });
    }

    fn write(
        &self,
        account: &SecretName,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        let written = self.secrets.set(account, value);
        let was_written = written.is_ok();
        if let Err(message) = written {
            log::warn!("saved settings: {}", refused(account, message));
        }
        let ended = self.end(account, was_written);
        drop(self.clean_up(&account.host));
        ended
    }

    pub(in crate::saved_settings) async fn store_secret(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        let Some((account, value)) = self.begin(name, |_, _| Some(value.into()))? else {
            return Ok(SaveOutcome::Saved);
        };
        let saved = self.clone();
        tokio::task::spawn_blocking(move || saved.write(&account, &value))
            .await
            .map_err(|err| Error::Backend(err.to_string()))?
    }

    pub(super) fn protect(
        &self,
        name: &SecretName,
    ) -> crate::Result<()> {
        let begun = self.begin(name, |saved, unsaved| {
            let in_file = saved.arrows.get(&name.arrow)?.values.get(&name.variable)?;
            unsaved.get(name).is_none().then(|| in_file.clone())
        })?;
        let Some((account, value)) = begun else {
            return Ok(());
        };
        self.write(&account, &value).map(drop)
    }
}
