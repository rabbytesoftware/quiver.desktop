use crate::domain::DownloadJob;

#[derive(Clone, Copy, Debug)]
pub enum LibraryRead<'a> {
    WithoutQueue,
    Complete(&'a [DownloadJob]),
    Live(&'a [DownloadJob]),
}

impl<'a> LibraryRead<'a> {
    pub(super) fn jobs(self) -> &'a [DownloadJob] {
        match self {
            Self::WithoutQueue => &[],
            Self::Complete(jobs) | Self::Live(jobs) => jobs,
        }
    }
}
