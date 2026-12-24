use quiver_platform::downloads::DownloadPlace;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StartedDownload {
    pub from: String,
    pub place: DownloadPlace,
    pub is_told: bool,
}
