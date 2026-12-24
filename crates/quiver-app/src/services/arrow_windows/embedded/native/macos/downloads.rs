use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use quiver_platform::macos::{DownloadId, DownloadListener, PlaceAnswer};

use crate::services::arrow_windows::embedded::page::{DownloadDesk, EndedDownload, SuggestedName};

type Places = Rc<RefCell<HashMap<DownloadId, Option<PathBuf>>>>;

pub(super) struct Downloads {
    desk: DownloadDesk,
    places: Places,
}

impl Downloads {
    pub fn at(desk: DownloadDesk) -> Self {
        Self {
            desk,
            places: Places::default(),
        }
    }

    fn has_ended(
        &self,
        download: DownloadId,
        end: impl FnOnce(PathBuf) -> EndedDownload,
    ) {
        let written = self.places.borrow_mut().remove(&download).flatten();
        if let Some(written) = written {
            self.desk.has_ended(end(written));
        }
    }
}

impl DownloadListener for Downloads {
    fn asks_for_a_place(
        &self,
        download: DownloadId,
        from: String,
        name: String,
        answer: PlaceAnswer,
    ) {
        self.places.borrow_mut().insert(download, None);
        let (places, desk) = (self.places.clone(), self.desk.clone());
        let answer = move |written| save_to(written, download, answer, &places, &desk);
        let suggested = SuggestedName::AsThePageGaveIt(name);
        self.desk.begin(from, suggested, Instant::now(), answer);
    }

    fn has_finished(
        &self,
        download: DownloadId,
    ) {
        self.has_ended(download, |written| EndedDownload {
            written,
            is_whole: true,
        });
    }

    fn has_failed(
        &self,
        download: DownloadId,
        reason: &str,
    ) {
        log::warn!("WebKit gave up a download: {reason}");
        self.has_ended(download, |written| EndedDownload {
            written,
            is_whole: false,
        });
    }
}

fn save_to(
    written: Option<PathBuf>,
    download: DownloadId,
    answer: PlaceAnswer,
    places: &Places,
    desk: &DownloadDesk,
) {
    let still_waits = places.borrow_mut().remove(&download).is_some();
    let Some(written) = written else {
        return answer.refuse();
    };
    if !still_waits {
        answer.refuse();
        return desk.has_ended(EndedDownload {
            written,
            is_whole: false,
        });
    }
    places.borrow_mut().insert(download, Some(written.clone()));
    answer.save_to(&written);
}
