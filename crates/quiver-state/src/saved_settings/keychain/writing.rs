use super::{refused, SecretName};
use crate::saved_settings::{SavedSettings, NOTHING};

const ACCOUNT_IN_USE: &str = "its account still has the secret of another version";

impl SavedSettings {
    fn is_taken(
        &self,
        account: &SecretName,
    ) -> crate::Result<bool> {
        Ok(self.read_host(&account.host)?.is_used_by_another(account))
    }

    fn free_account(
        &self,
        account: &SecretName,
    ) -> crate::Result<()> {
        self.rename_moved(&account.host)?;
        if !self.is_taken(account)? {
            return Ok(());
        }
        self.save_ordinary(account, NOTHING)?;
        self.rename_moved(&account.host)?;
        match self.is_taken(account)? {
            true => Err(refused(account, ACCOUNT_IN_USE.into())),
            false => Ok(()),
        }
    }

    pub(in crate::saved_settings) fn write_secret(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<()> {
        self.free_account(name)?;
        self.expect_in(name)?;
        self.secrets
            .set(name, value)
            .map_err(|message| refused(name, message))?;
        self.change_host(&name.host, |saved| saved.record_written(name))
    }
}
