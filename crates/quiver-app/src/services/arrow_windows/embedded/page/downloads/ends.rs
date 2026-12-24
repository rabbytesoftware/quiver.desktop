use quiver_platform::downloads::DownloadPlace;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Ends {
    pub whole: Option<DownloadPlace>,
    pub discarded: Vec<DownloadPlace>,
    pub told: Vec<DownloadPlace>,
    pub unnamed: usize,
}
