use std::sync::Arc;

use tokio::task::JoinHandle;

use super::library_keeper::LibraryKeeper;
use crate::core_api::CoreApi;
use crate::domain::LastReturn;
use crate::downloads::DownloadStore;
use crate::queries::output::fetch_last_printed;
use crate::transport::backoff::Backoff;
use crate::{Error, Result};

pub(super) struct PrintedReasons {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) downloads: DownloadStore,
    pub(super) keeper: LibraryKeeper,
}

fn is_final(err: &Error) -> bool {
    err.is_answered() && !err.is_not_ready()
}

impl PrintedReasons {
    async fn read(
        &self,
        row: &str,
        last: &LastReturn,
    ) -> Result<Option<String>> {
        let pinned = self.api.pin().await;
        if pinned.host != self.keeper.host() {
            return Err(Error::HostChanged);
        }
        fetch_last_printed(pinned.api.as_ref(), row, last.method_name()).await
    }

    async fn read_all(&self) -> Result<()> {
        let host = self.keeper.host();
        let next = || {
            self.downloads
                .read(host, |downloads| downloads.run_to_read())
        };
        while let Some((row, last)) = next() {
            let line = match self.read(&row, &last).await {
                Ok(line) => line,
                Err(err) => {
                    let reason = err.without_what_core_said();
                    log::warn!("{row}: what its last run printed could not be read: {reason}");
                    if !is_final(&err) {
                        return Err(err);
                    }
                    None
                }
            };
            let run = last.execution_id.unwrap_or_default();
            self.downloads.note_printed(host, &run, line);
        }
        Ok(())
    }

    async fn follow(self) {
        let mut runs = self.downloads.store().subscribe();
        let mut backoff = Backoff::default();
        loop {
            let connection = self.keeper.connection();
            let is_unanswered = self.read_all().await.is_err();
            if !is_unanswered {
                backoff.reset();
            }
            let changed = tokio::select! {
                () = backoff.wait(), if is_unanswered => Ok(()),
                changed = runs.changed() => changed,
                () = self.keeper.wait_for_a_connection_after(connection) => Ok(()),
            };
            if changed.is_err() {
                return;
            }
        }
    }

    pub(super) fn open(self) -> JoinHandle<()> {
        tokio::spawn(self.follow())
    }
}
