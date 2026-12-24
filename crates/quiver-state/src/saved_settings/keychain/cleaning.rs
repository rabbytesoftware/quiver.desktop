use std::sync::{Arc, OnceLock};
use std::time::Duration;

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;
use tokio::time::timeout;

use super::clean_up::CleanUp;
use super::{refused, SecretName};
use crate::saved_settings::{hold, SavedSettings};
use crate::Error;

pub(super) const LONGEST_DELETION: Duration = Duration::from_secs(60);

pub(in crate::saved_settings) type CleaningQueue = Arc<OnceLock<UnboundedSender<CleanUp>>>;

async fn run(mut queue: UnboundedReceiver<CleanUp>) {
    while let Some(clean_up) = queue.recv().await {
        clean_up.run().await;
    }
}

fn start() -> UnboundedSender<CleanUp> {
    let (add, queue) = unbounded_channel();
    tokio::spawn(run(queue));
    add
}

impl SavedSettings {
    fn unused_accounts(
        &self,
        host: &str,
    ) -> crate::Result<Vec<SecretName>> {
        let writing = hold(&self.writing);
        let saved = self.read_host(host)?;
        let is_unused = |account: &&SecretName| {
            !saved.is_used(account) && !writing.accounts_in_use.contains(account)
        };
        Ok(saved.to_delete.iter().filter(is_unused).cloned().collect())
    }

    fn delete_account(
        &self,
        account: &SecretName,
    ) -> crate::Result<()> {
        let deleted = self.secrets.delete(account);
        let mut writing = hold(&self.writing);
        writing.accounts_in_use.remove(account);
        deleted.map_err(|message| refused(account, message))?;
        self.apply(&writing, &account.host, |saved, _| {
            saved.to_delete.remove(account);
        })
    }

    async fn delete_in_time(
        &self,
        account: SecretName,
    ) -> crate::Result<()> {
        hold(&self.writing).accounts_in_use.insert(account.clone());
        let (saved, asked) = (self.clone(), account.clone());
        let deleting = tokio::task::spawn_blocking(move || saved.delete_account(&asked));
        match timeout(LONGEST_DELETION, deleting).await {
            Ok(ended) => ended.unwrap_or_else(|err| Err(Error::Backend(err.to_string()))),
            Err(_) => Err(refused(&account, "the keychain did not answer".into())),
        }
    }

    pub(super) async fn delete_unused(
        &self,
        host: &str,
    ) {
        let accounts = self.unused_accounts(host).unwrap_or_else(|err| {
            log::warn!("saved settings: {err}");
            Vec::new()
        });
        for account in accounts {
            if let Err(err) = self.delete_in_time(account).await {
                log::warn!("saved settings: a secret waits to be deleted: {err}");
            }
        }
    }

    fn clean_up_hosts(
        &self,
        hosts: Vec<String>,
    ) -> oneshot::Receiver<()> {
        let (done, wait_done) = oneshot::channel();
        let saved = self.clone();
        let clean_up = CleanUp { saved, hosts, done };
        if self.cleaning.get_or_init(start).send(clean_up).is_err() {
            log::warn!("saved settings: the clean-up waits for the next start");
        }
        wait_done
    }

    pub fn clean_up(
        &self,
        host: &str,
    ) -> oneshot::Receiver<()> {
        self.clean_up_hosts(vec![host.into()])
    }

    pub fn clean_up_every_host(&self) -> oneshot::Receiver<()> {
        let hosts = self.file.hosts().unwrap_or_else(|err| {
            log::warn!("saved settings: {err}");
            Vec::new()
        });
        self.clean_up_hosts(hosts)
    }
}
