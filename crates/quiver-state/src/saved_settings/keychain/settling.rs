use super::{refused, SecretName};
use crate::saved_settings::{hold, SavedSettings};

impl SavedSettings {
    fn delete_leftover(
        &self,
        name: &SecretName,
    ) -> crate::Result<()> {
        self.secrets
            .delete(name)
            .map_err(|message| refused(name, message))?;
        let writing = hold(&self.writing);
        self.apply(&writing, &name.host, |saved| {
            saved.to_delete.remove(name);
        })
    }

    fn delete_leftovers(
        &self,
        host: &str,
    ) -> crate::Result<()> {
        let saved = self.read_host(host)?;
        let unused = saved.to_delete.iter().filter(|name| !saved.is_used(name));
        for name in unused {
            if let Err(err) = self.delete_leftover(name) {
                log::warn!("saved settings: a secret waits to be deleted: {err}");
            }
        }
        Ok(())
    }

    pub fn settle_every_host(&self) {
        match self.file.hosts() {
            Ok(hosts) => hosts.iter().for_each(|host| self.settle(host)),
            Err(err) => log::warn!("saved settings: {err}"),
        }
    }

    pub fn settle(
        &self,
        host: &str,
    ) {
        let _using = hold(&self.using_keychain);
        let settled = self
            .rename_moved(host)
            .and_then(|()| self.delete_leftovers(host));
        if let Err(err) = settled {
            log::warn!("saved settings: the keychain is behind: {err}");
        }
    }
}
