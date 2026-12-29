use std::sync::Arc;

use tokio::task::JoinHandle;

use crate::core_api::CoreApi;
use crate::domain::LastReturn;
use crate::downloads::DownloadStore;
use crate::queries::output::fetch_last_printed;
use crate::transport::backoff::Backoff;
use crate::{Error, Result};

pub(super) struct PrintedReasons {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) downloads: DownloadStore,
    pub(super) host: String,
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
        if pinned.host != self.host {
            return Err(Error::HostChanged);
        }
        fetch_last_printed(pinned.api.as_ref(), row, last.method_name()).await
    }

    async fn line_of(
        &self,
        row: &str,
        last: &LastReturn,
    ) -> Result<Option<String>> {
        let err = match self.read(row, last).await {
            Ok(line) => return Ok(line),
            Err(err) => err,
        };
        let reason = err.without_what_core_said();
        log::warn!("{row}: what its last run printed could not be read: {reason}");
        match is_final(&err) {
            true => Ok(None),
            false => Err(err),
        }
    }

    async fn read_all(&self) -> Result<()> {
        let host = &self.host;
        let next = || {
            self.downloads
                .read(host, |downloads| downloads.run_to_read())
        };
        while let Some((row, last)) = next() {
            let line = self.line_of(&row, &last).await?;
            let run = last.execution_id.unwrap_or_default();
            self.downloads.note_printed(host, &run, line);
        }
        Ok(())
    }

    async fn follow(self) {
        let mut runs = self.downloads.store().subscribe();
        let mut backoff = Backoff::default();
        loop {
            let is_unanswered = self.read_all().await.is_err();
            if !is_unanswered {
                backoff.reset();
            }
            let changed = tokio::select! {
                () = backoff.wait(), if is_unanswered => Ok(()),
                changed = runs.changed() => changed,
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
