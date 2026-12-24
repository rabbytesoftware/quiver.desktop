use std::sync::{Arc, OnceLock};

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

use super::{refused, SecretName};
use crate::saved_settings::{hold, SavedSettings};

type Work = Box<dyn FnOnce() + Send>;

pub(in crate::saved_settings) type CleaningQueue = Arc<OnceLock<UnboundedSender<Work>>>;

async fn run(mut queue: UnboundedReceiver<Work>) {
    while let Some(work) = queue.recv().await {
        if let Err(err) = tokio::task::spawn_blocking(work).await {
            log::error!("saved settings: {err}");
        }
    }
}

fn start() -> UnboundedSender<Work> {
    let (add, queue) = unbounded_channel();
    tokio::spawn(run(queue));
    add
}

impl SavedSettings {
    fn in_background(
        &self,
        work: impl FnOnce(&Self) + Send + 'static,
    ) -> oneshot::Receiver<()> {
        let (done, wait_done) = oneshot::channel();
        let saved = self.clone();
        let work = move || {
            work(&saved);
            done.send(()).ok();
        };
        if self
            .cleaning
            .get_or_init(start)
            .send(Box::new(work))
            .is_err()
        {
            log::warn!("saved settings: the clean-up waits for the next start");
        }
        wait_done
    }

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
        self.secrets
            .delete(account)
            .map_err(|message| refused(account, message))?;
        self.apply(&hold(&self.writing), &account.host, |saved, _| {
            saved.to_delete.remove(account);
        })
    }

    pub(super) fn delete_unused(
        &self,
        host: &str,
    ) {
        let accounts = self.unused_accounts(host).unwrap_or_else(|err| {
            log::warn!("saved settings: {err}");
            Vec::new()
        });
        for account in accounts {
            if let Err(err) = self.delete_account(&account) {
                log::warn!("saved settings: a secret waits to be deleted: {err}");
            }
        }
    }

    pub fn clean_up(
        &self,
        host: &str,
    ) -> oneshot::Receiver<()> {
        let host = host.to_string();
        self.in_background(move |saved| saved.delete_unused(&host))
    }

    pub fn clean_up_every_host(&self) -> oneshot::Receiver<()> {
        self.in_background(|saved| match saved.file.hosts() {
            Ok(hosts) => hosts.iter().for_each(|host| saved.delete_unused(host)),
            Err(err) => log::warn!("saved settings: {err}"),
        })
    }

    pub(in crate::saved_settings) fn protect_later(
        &self,
        name: SecretName,
    ) {
        drop(self.in_background(move |saved| {
            if let Err(err) = saved.protect(&name) {
                log::warn!("saved settings: {err}");
            }
        }));
    }
}
