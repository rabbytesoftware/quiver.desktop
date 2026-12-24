use std::collections::BTreeSet;

use super::{refused, SecretName};
use crate::saved_settings::SavedSettings;

impl SavedSettings {
    pub(super) fn expect_in(
        &self,
        account: &SecretName,
    ) -> crate::Result<()> {
        self.change_host(&account.host, |saved| {
            saved.to_delete.insert(account.clone());
        })
    }

    fn rename_secret(
        &self,
        from: &SecretName,
        to: &SecretName,
    ) -> crate::Result<()> {
        let value = self
            .secrets
            .get(from)
            .map_err(|message| refused(from, message))?;
        self.expect_in(to)?;
        let written = match value {
            Some(value) => self.secrets.set(to, &value),
            None => self.secrets.delete(to),
        };
        written.map_err(|message| refused(to, message))?;
        self.change_host(&to.host, |saved| saved.record_renamed(from, to))
    }

    pub(super) fn rename_moved(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        let mut tried = BTreeSet::new();
        while let Some((from, to)) = self.read_host(host)?.next_rename(host, &tried) {
            if let Err(err) = self.rename_secret(&from, &to) {
                log::warn!("saved settings: a secret waits for its new account: {err}");
            }
            tried.insert(to);
        }
        Ok(())
    }
}
