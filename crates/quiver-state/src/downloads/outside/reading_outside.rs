use std::sync::Arc;

use futures_util::future::join_all;

use super::{OutsideArrow, OutsideRead};
use crate::core_api::CoreApi;
use crate::downloads::DownloadStore;
use crate::queries::arrow::fetch_arrow_detail;

#[derive(Clone)]
pub struct ReadingOutside {
    pub api: Arc<dyn CoreApi>,
    pub downloads: DownloadStore,
    pub host: String,
    pub platform: Option<String>,
}

impl ReadingOutside {
    pub async fn read(
        self,
        arrows: Vec<String>,
    ) {
        let pinned = self.api.pin().await;
        let is_here = pinned.host == self.host;
        let reads = arrows.iter().map(|arrow| async {
            let read = match is_here {
                true => self.answer(pinned.api.as_ref(), arrow).await,
                false => OutsideRead::Unanswered,
            };
            self.downloads.note_outside(&self.host, arrow, read);
        });
        join_all(reads).await;
    }

    async fn answer(
        &self,
        api: &dyn CoreApi,
        arrow: &str,
    ) -> OutsideRead {
        match fetch_arrow_detail(api, arrow).await {
            Ok(detail) => OutsideRead::Answered(Box::new(OutsideArrow::of(
                &detail,
                self.platform.as_deref(),
            ))),
            Err(err) => {
                let reason = err.without_what_core_said();
                log::warn!("{arrow}: its card on Downloads stays without its picture: {reason}");
                OutsideRead::Unanswered
            }
        }
    }
}
