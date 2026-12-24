use quiver_platform::downloads::DownloadPlace;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Ends {
    pub whole: Option<DownloadPlace>,
    pub failed: Vec<DownloadPlace>,
}
