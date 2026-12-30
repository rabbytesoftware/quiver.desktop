use super::{DownloadId, PlaceAnswer};

pub trait DownloadListener {
    fn asks_for_a_place(
        &self,
        download: DownloadId,
        from: String,
        name: String,
        answer: PlaceAnswer,
    );

    fn has_finished(
        &self,
        download: DownloadId,
    );

    fn has_failed(
        &self,
        download: DownloadId,
        reason: &str,
    );
}
